// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/cbor_test.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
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
    UniquePtrParseCBORTestUnexpectedEofInMapErrorTest, UniquePtrParseCBORTestUnsupportedValueErrorTest,
    UniquePtrParserHandler, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, add_move, add_move_move, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::PairStringBasicStringConstStringBasicStringConst;
use crate::lib::vector::{
    VectorEnvelopeEncoder, VectorF64Allocator, VectorI32Allocator, VectorStringAllocator,
    VectorStringPairAllocatorString, VectorTestCase, VectorTestCase_2, VectorTestCase_3, VectorTestCase_4,
    VectorU16Allocator, VectorWasmType,
};
use crate::src::base::logging::v8_fatal;
use crate::src::copies::base::logging::cmp_eq_impl_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::FloatingEqMatcher;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreArrayMatcher, PredicateFormatterFromMatcher, PredicateFormatterFromMatcherString, double_eq,
    elements_are_array, elements_are_array_2, make_predicate_formatter_from_matcher,
    make_predicate_formatter_from_matcher_2, make_predicate_formatter_from_matcher_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{EqMatcher, Matcher, eq, eq_string};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, TypeParameterizedTest, generate_names,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::TypesString;
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::inspector_protocol::crdtp::cbor::{
    CBORTokenTag, CBORTokenizer, EnvelopeEncoder, EnvelopeHeader, MajorType, append_string8_entry_to_cbor_map,
    check_cbor_message, encode_binary, encode_double, encode_false, encode_from_latin1, encode_from_utf16,
    encode_indefinite_length_array_start, encode_indefinite_length_map_start, encode_int32, encode_null, encode_stop,
    encode_string16, encode_string8, encode_true, get_string8_value_from_map, has_key_in_map, is_cbor_message,
    new_cbor_encoder, parse_cbor, write_token_start,
};
use crate::third_party::inspector_protocol::crdtp::json::{new_json_encoder_string, parse_json};
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandlerVtable;
use crate::third_party::inspector_protocol::crdtp::span::{span_from, span_from_string, span_from_vector};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status, StatusOr};
use crate::third_party::inspector_protocol::crdtp::status_test_support::{status_is, status_is_ok};
use crate::third_party::inspector_protocol::crdtp::test_platform_v8::utf16_to_utf8;
use crate::third_party::libc__::src::src::string::{to_string, to_string_f64};

// =============================================================================
// Detecting CBOR content
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCBORMessageSomeSmokeTestsTest {
    pub base: Test,
}

impl IsCBORMessageSomeSmokeTestsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, empty = VectorWasmType::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_cbor_message(span_from_vector::<u8>(
                        &raw const empty
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        34,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCBORMessage(SpanFrom(empty))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        rt::object!(
            hello = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[b'H', b'e', b'l', b'o', b' ', b't', b'h', b'e', b'r', b'e', b'!'] as *const [u8; 11]
                    as *const u8,
                __size: 11
            })
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_cbor_message(span_from_vector::<u8>(hello))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        37,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCBORMessage(SpanFrom(hello))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        rt::object!(
            example = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 0] as *const [u8; 6] as *const u8,
                __size: 6
            })
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_cbor_message(span_from_vector::<u8>(example))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        39,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCBORMessage(SpanFrom(example))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        rt::object!(
            one = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 1, 1] as *const [u8; 7] as *const u8,
                __size: 7
            })
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_cbor_message(span_from_vector::<u8>(one))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        41,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCBORMessage(SpanFrom(one))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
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
        rt::temp!(t_4, UniquePtrIsCBORMessageSomeSmokeTestsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IsCBORMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SomeSmokeTests".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                32,
            ),
            UniquePtrIsCBORMessageSomeSmokeTestsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IsCBORMessageSomeSmokeTestsTest>>(
                    TestFactoryImplVtable::<IsCBORMessageSomeSmokeTestsTest>::new_is_cbor_message_some_smoke_tests_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IsCBORMessageSomeSmokeTestsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IS_CBOR_MESSAGE_SOME_SMOKE_TESTS_TEST_VTABLE.0.0.slots as *const rt::Table;
        // =============================================================================
        // Detecting CBOR content
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: IsCBORMessageSomeSmokeTestsTestVtable {
        destroy: IsCBORMessageSomeSmokeTestsTest::destroy,
        delete: |p0| unsafe {
            IsCBORMessageSomeSmokeTestsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IsCBORMessageSomeSmokeTestsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessageSmallestValidExampleTest {
    pub base: Test,
}

impl CheckCBORMessageSmallestValidExampleTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The smallest example that we consider valid for this lightweight check is
        // an empty dictionary inside of an envelope.
        rt::object!(
            empty_dict = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()]
                    as *const [u8; 8] as *const u8,
                __size: 8
            })
        );
        let status = check_cbor_message(span_from_vector::<u8>(empty_dict));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CHECK_CBOR_MESSAGE_SMALLEST_VALID_EXAMPLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_check_cbor_message_smallest_valid_example_test_test_info() {
    *CHECK_CBOR_MESSAGE_SMALLEST_VALID_EXAMPLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCheckCBORMessageSmallestValidExampleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CheckCBORMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallestValidExample".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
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
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                44,
            ),
            UniquePtrCheckCBORMessageSmallestValidExampleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CheckCBORMessageSmallestValidExampleTest>>(TestFactoryImplVtable::<CheckCBORMessageSmallestValidExampleTest>::new_check_cbor_message_smallest_valid_example_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckCBORMessageSmallestValidExampleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const CHECK_CBOR_MESSAGE_SMALLEST_VALID_EXAMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: CheckCBORMessageSmallestValidExampleTestVtable {
        destroy: CheckCBORMessageSmallestValidExampleTest::destroy,
        delete: |p0| unsafe {
            CheckCBORMessageSmallestValidExampleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CheckCBORMessageSmallestValidExampleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessageValidCBORButNotValidMessageTest {
    pub base: Test,
}

impl CheckCBORMessageValidCBORButNotValidMessageTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The CBOR parser supports parsing values that aren't messages. E.g., this is
        // the encoded unsigned int 7 (CBOR really encodes it as a single byte with
        // value 7).
        rt::object!(
            not_a_message =
                VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                    __begin: &[7u8] as *const [u8; 1] as *const u8,
                    __size: 1
                })
        );
        // Show that the parser (happily) decodes it into JSON
        rt::object!(basic_string<i8>, json = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(json, &raw mut status));
        parse_cbor(span_from_vector::<u8>(not_a_message), json_writer.get());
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 2], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"7\"".as_ptr(),
                c"json".as_ptr(),
                rt::literal(b"7\0"),
                json,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // ... but it's not a message.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_INVALID_START_BYTE, 0);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"CheckCBORMessage(SpanFrom(not_a_message))".as_ptr(),
                    &check_cbor_message(span_from_vector::<u8>(not_a_message)),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CHECK_CBOR_MESSAGE_VALID_CBOR_BUT_NOT_VALID_MESSAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_check_cbor_message_valid_cbor_but_not_valid_message_test_test_info() {
    *CHECK_CBOR_MESSAGE_VALID_CBOR_BUT_NOT_VALID_MESSAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCheckCBORMessageValidCBORButNotValidMessageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CheckCBORMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ValidCBORButNotValidMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    53,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                53,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                53,
            ),
            UniquePtrCheckCBORMessageValidCBORButNotValidMessageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CheckCBORMessageValidCBORButNotValidMessageTest>>(TestFactoryImplVtable::<CheckCBORMessageValidCBORButNotValidMessageTest>::new_check_cbor_message_valid_cbor_but_not_valid_message_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckCBORMessageValidCBORButNotValidMessageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const CHECK_CBOR_MESSAGE_VALID_CBOR_BUT_NOT_VALID_MESSAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: CheckCBORMessageValidCBORButNotValidMessageTestVtable {
        destroy: CheckCBORMessageValidCBORButNotValidMessageTest::destroy,
        delete: |p0| unsafe {
            CheckCBORMessageValidCBORButNotValidMessageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CheckCBORMessageValidCBORButNotValidMessageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessageEmptyMessageTest {
    pub base: Test,
}

impl CheckCBORMessageEmptyMessageTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, empty = VectorWasmType::new());
        let status = check_cbor_message(span_from_vector::<u8>(&raw const empty));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 0);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CHECK_CBOR_MESSAGE_EMPTY_MESSAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_check_cbor_message_empty_message_test_test_info() {
    *CHECK_CBOR_MESSAGE_EMPTY_MESSAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCheckCBORMessageEmptyMessageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CheckCBORMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                73,
            ),
            UniquePtrCheckCBORMessageEmptyMessageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CheckCBORMessageEmptyMessageTest>>(TestFactoryImplVtable::<CheckCBORMessageEmptyMessageTest>::new_check_cbor_message_empty_message_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckCBORMessageEmptyMessageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const CHECK_CBOR_MESSAGE_EMPTY_MESSAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: CheckCBORMessageEmptyMessageTestVtable {
        destroy: CheckCBORMessageEmptyMessageTest::destroy,
        delete: |p0| unsafe {
            CheckCBORMessageEmptyMessageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CheckCBORMessageEmptyMessageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessageInvalidStartByteTest {
    pub base: Test,
}

impl CheckCBORMessageInvalidStartByteTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Here we test that some actual json, which usually starts with {, is not
        // considered CBOR. CBOR messages must start with 0xd8, 0x5a, the envelope
        // start bytes.
        let status = check_cbor_message(span_from(c"{\"msg\": \"Hello, world.\"}".as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_INVALID_START_BYTE, 0);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CHECK_CBOR_MESSAGE_INVALID_START_BYTE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_check_cbor_message_invalid_start_byte_test_test_info() {
    *CHECK_CBOR_MESSAGE_INVALID_START_BYTE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCheckCBORMessageInvalidStartByteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CheckCBORMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidStartByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                79,
            ),
            UniquePtrCheckCBORMessageInvalidStartByteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CheckCBORMessageInvalidStartByteTest>>(TestFactoryImplVtable::<CheckCBORMessageInvalidStartByteTest>::new_check_cbor_message_invalid_start_byte_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckCBORMessageInvalidStartByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const CHECK_CBOR_MESSAGE_INVALID_START_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: CheckCBORMessageInvalidStartByteTestVtable {
        destroy: CheckCBORMessageInvalidStartByteTest::destroy,
        delete: |p0| unsafe {
            CheckCBORMessageInvalidStartByteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CheckCBORMessageInvalidStartByteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessageInvalidEnvelopesTest {
    pub base: Test,
}

impl CheckCBORMessageInvalidEnvelopesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a] as *const [u8; 2] as *const u8,
                __size: 2
            })
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 2);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"CheckCBORMessage(SpanFrom(bytes))".as_ptr(),
                    &check_cbor_message(span_from_vector::<u8>(bytes)),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        VectorWasmType::assign_initializer_list_initializer_list_3(
            bytes,
            initializer_list::<u8> { __begin: &[0xd8u8, 0x5a, 0] as *const [u8; 3] as *const u8, __size: 3 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 3);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"CheckCBORMessage(SpanFrom(bytes))".as_ptr(),
                    &check_cbor_message(span_from_vector::<u8>(bytes)),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        VectorWasmType::assign_initializer_list_initializer_list_3(
            bytes,
            initializer_list::<u8> { __begin: &[0xd8u8, 0x5a, 0, 0] as *const [u8; 4] as *const u8, __size: 4 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 4);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"CheckCBORMessage(SpanFrom(bytes))".as_ptr(),
                    &check_cbor_message(span_from_vector::<u8>(bytes)),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        VectorWasmType::assign_initializer_list_initializer_list_3(
            bytes,
            initializer_list::<u8> { __begin: &[0xd8u8, 0x5a, 0, 0, 0] as *const [u8; 5] as *const u8, __size: 5 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 5);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"CheckCBORMessage(SpanFrom(bytes))".as_ptr(),
                    &check_cbor_message(span_from_vector::<u8>(bytes)),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        VectorWasmType::assign_initializer_list_initializer_list_3(
            bytes,
            initializer_list::<u8> { __begin: &[0xd8u8, 0x5a, 0, 0, 0, 0] as *const [u8; 6] as *const u8, __size: 6 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE, 6);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"CheckCBORMessage(SpanFrom(bytes))".as_ptr(),
                    &check_cbor_message(span_from_vector::<u8>(bytes)),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CHECK_CBOR_MESSAGE_INVALID_ENVELOPES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_check_cbor_message_invalid_envelopes_test_test_info() {
    *CHECK_CBOR_MESSAGE_INVALID_ENVELOPES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCheckCBORMessageInvalidEnvelopesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CheckCBORMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidEnvelopes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    87,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                87,
            ),
            UniquePtrCheckCBORMessageInvalidEnvelopesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CheckCBORMessageInvalidEnvelopesTest>>(TestFactoryImplVtable::<CheckCBORMessageInvalidEnvelopesTest>::new_check_cbor_message_invalid_envelopes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckCBORMessageInvalidEnvelopesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const CHECK_CBOR_MESSAGE_INVALID_ENVELOPES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: CheckCBORMessageInvalidEnvelopesTestVtable {
        destroy: CheckCBORMessageInvalidEnvelopesTest::destroy,
        delete: |p0| unsafe {
            CheckCBORMessageInvalidEnvelopesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CheckCBORMessageInvalidEnvelopesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessageMapStartExpectedTest {
    pub base: Test,
}

impl CheckCBORMessageMapStartExpectedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 1] as *const [u8; 6] as *const u8,
                __size: 6
            })
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, 6);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"CheckCBORMessage(SpanFrom(bytes))".as_ptr(),
                    &check_cbor_message(span_from_vector::<u8>(bytes)),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CHECK_CBOR_MESSAGE_MAP_START_EXPECTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_check_cbor_message_map_start_expected_test_test_info() {
    *CHECK_CBOR_MESSAGE_MAP_START_EXPECTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCheckCBORMessageMapStartExpectedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CheckCBORMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MapStartExpected".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                105,
            ),
            UniquePtrCheckCBORMessageMapStartExpectedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CheckCBORMessageMapStartExpectedTest>>(TestFactoryImplVtable::<CheckCBORMessageMapStartExpectedTest>::new_check_cbor_message_map_start_expected_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckCBORMessageMapStartExpectedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const CHECK_CBOR_MESSAGE_MAP_START_EXPECTED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: CheckCBORMessageMapStartExpectedTestVtable {
        destroy: CheckCBORMessageMapStartExpectedTest::destroy,
        delete: |p0| unsafe {
            CheckCBORMessageMapStartExpectedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CheckCBORMessageMapStartExpectedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// =============================================================================
// Encoding individual CBOR items
// cbor::CBORTokenizer - for parsing individual CBOR items
// =============================================================================

///
/// encode_int32 / CBORTokenTag::INT32
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtrips23Test {
    pub base: Test,
}

impl EncodeDecodeInt32TestRoundtrips23Test {
    pub unsafe fn test_body(this: *mut Self) {
        // This roundtrips the int32_t value 23 through the pair of encode_int32 /
        // CBORTokenizer; this is interesting since 23 is encoded as a single byte.
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_int32(23, &raw mut encoded);
        // first three bits: major type = 0; remaining five bits: additional info =
        // value 23.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(array<u8, 1>);
                rt::temp!(t_2, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_3.p(), {
                    elements_are_array::<array<u8, 1>>(t_2.p(), {
                        t = array::<u8, 1> { __elems: [23] };
                        &raw const t
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_3.live(), c"encoded".as_ptr(), &raw const encoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::INT32".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::INT32,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"23".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &23,
                &CBORTokenizer::get_int32(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DONE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS23_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips23_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS23_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeInt32TestRoundtrips23Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Roundtrips23".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    119,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                119,
            ),
            UniquePtrEncodeDecodeInt32TestRoundtrips23Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeInt32TestRoundtrips23Test>>(TestFactoryImplVtable::<EncodeDecodeInt32TestRoundtrips23Test>::new_encode_decode_int32_test_roundtrips23_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32TestRoundtrips23Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ENCODE_DECODE_INT32_TEST_ROUNDTRIPS23_TEST_VTABLE.0.0.slots as *const rt::Table;
        // =============================================================================
        // Encoding individual CBOR items
        // cbor::CBORTokenizer - for parsing individual CBOR items
        // =============================================================================

        //
        // encode_int32 / CBORTokenTag::INT32
        //
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32TestRoundtrips23TestVtable {
        destroy: EncodeDecodeInt32TestRoundtrips23Test::destroy,
        delete: |p0| unsafe {
            EncodeDecodeInt32TestRoundtrips23Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeInt32TestRoundtrips23Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtripsUint8Test {
    pub base: Test,
}

impl EncodeDecodeInt32TestRoundtripsUint8Test {
    pub unsafe fn test_body(this: *mut Self) {
        // This roundtrips the int32_t value 42 through the pair of encode_int32 /
        // CBORTokenizer. This is different from Roundtrip23 because 42 is encoded
        // in an extra byte after the initial one.
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_int32(42, &raw mut encoded);
        // first three bits: major type = 0;
        // remaining five bits: additional info = 24, indicating payload is uint8.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(array<u8, 2>);
                rt::temp!(t_2, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_3.p(), {
                    elements_are_array::<array<u8, 2>>(t_2.p(), {
                        t = array::<u8, 2> { __elems: [24, 42] };
                        &raw const t
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_3.live(), c"encoded".as_ptr(), &raw const encoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::INT32".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::INT32,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &42,
                &CBORTokenizer::get_int32(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DONE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT8_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips_uint8_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeInt32TestRoundtripsUint8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RoundtripsUint8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    136,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                136,
            ),
            UniquePtrEncodeDecodeInt32TestRoundtripsUint8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeInt32TestRoundtripsUint8Test>>(TestFactoryImplVtable::<EncodeDecodeInt32TestRoundtripsUint8Test>::new_encode_decode_int32_test_roundtrips_uint8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32TestRoundtripsUint8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT8_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32TestRoundtripsUint8TestVtable {
        destroy: EncodeDecodeInt32TestRoundtripsUint8Test::destroy,
        delete: |p0| unsafe {
            EncodeDecodeInt32TestRoundtripsUint8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeInt32TestRoundtripsUint8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtripsUint16Test {
    pub base: Test,
}

impl EncodeDecodeInt32TestRoundtripsUint16Test {
    pub unsafe fn test_body(this: *mut Self) {
        // 500 is encoded as a uint16 after the initial byte.
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_int32(500, &raw mut encoded);
        // 1 for initial byte, 2 for uint16.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"encoded.size()".as_ptr(),
                &3,
                &VectorWasmType::size(&raw const encoded),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // first three bits: major type = 0;
        // remaining five bits: additional info = 25, indicating payload is uint16.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"25".as_ptr(),
                c"encoded[0]".as_ptr(),
                &25,
                VectorWasmType::index(&raw mut encoded, 0),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0x01".as_ptr(),
                c"encoded[1]".as_ptr(),
                &1,
                VectorWasmType::index(&raw mut encoded, 1),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0xf4".as_ptr(),
                c"encoded[2]".as_ptr(),
                &0xf4,
                VectorWasmType::index(&raw mut encoded, 2),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::INT32".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::INT32,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"500".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &500,
                &CBORTokenizer::get_int32(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DONE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT16_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips_uint16_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT16_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeInt32TestRoundtripsUint16Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RoundtripsUint16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    154,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                154,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                154,
            ),
            UniquePtrEncodeDecodeInt32TestRoundtripsUint16Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeInt32TestRoundtripsUint16Test>>(TestFactoryImplVtable::<EncodeDecodeInt32TestRoundtripsUint16Test>::new_encode_decode_int32_test_roundtrips_uint16_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32TestRoundtripsUint16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT16_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32TestRoundtripsUint16TestVtable {
        destroy: EncodeDecodeInt32TestRoundtripsUint16Test::destroy,
        delete: |p0| unsafe {
            EncodeDecodeInt32TestRoundtripsUint16Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeInt32TestRoundtripsUint16Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtripsInt32MaxTest {
    pub base: Test,
}

impl EncodeDecodeInt32TestRoundtripsInt32MaxTest {
    pub unsafe fn test_body(this: *mut Self) {
        // std::numeric_limits<int32_t> is encoded as a uint32 after the initial byte.
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_int32(i32::MAX, &raw mut encoded);
        // 1 for initial byte, 4 for the uint32.
        // first three bits: major type = 0;
        // remaining five bits: additional info = 26, indicating payload is uint32.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(array<u8, 5>);
                rt::temp!(t_2, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_3.p(), {
                    elements_are_array::<array<u8, 5>>(t_2.p(), {
                        t = array::<u8, 5> { __elems: [26, 0x7f, 0xff, 0xff, 0xff] };
                        &raw const t
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_3.live(), c"encoded".as_ptr(), &raw const encoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::INT32".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::INT32,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::max()".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &i32::MAX,
                &CBORTokenizer::get_int32(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DONE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips_int32_max_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeInt32TestRoundtripsInt32MaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RoundtripsInt32Max".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                174,
            ),
            UniquePtrEncodeDecodeInt32TestRoundtripsInt32MaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeInt32TestRoundtripsInt32MaxTest>>(TestFactoryImplVtable::<EncodeDecodeInt32TestRoundtripsInt32MaxTest>::new_encode_decode_int32_test_roundtrips_int32_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32TestRoundtripsInt32MaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32TestRoundtripsInt32MaxTestVtable {
        destroy: EncodeDecodeInt32TestRoundtripsInt32MaxTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeInt32TestRoundtripsInt32MaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeInt32TestRoundtripsInt32MaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtripsInt32MinTest {
    pub base: Test,
}

impl EncodeDecodeInt32TestRoundtripsInt32MinTest {
    pub unsafe fn test_body(this: *mut Self) {
        // std::numeric_limits<int32_t> is encoded as a uint32 (4 unsigned bytes)
        // after the initial byte, which effectively carries the sign by
        // designating the token as NEGATIVE.
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_int32(i32::MIN, &raw mut encoded);
        // 1 for initial byte, 4 for the uint32.
        // first three bits: major type = 1;
        // remaining five bits: additional info = 26, indicating payload is uint32.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(array<u8, 5>);
                rt::temp!(t_2, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_3.p(), {
                    elements_are_array::<array<u8, 5>>(t_2.p(), {
                        t = array::<u8, 5> { __elems: [(1 << 5) | 26, 0x7f, 0xff, 0xff, 0xff] };
                        &raw const t
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_3.live(), c"encoded".as_ptr(), &raw const encoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::INT32".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::INT32,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::min()".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &i32::MIN,
                &CBORTokenizer::get_int32(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // It's nice to see how the min int32 value reads in hex:
        // That is, -1 minus the unsigned payload (0x7fffffff, see above).
        let expected: i32 = -1 - 0x7fffffff;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &raw const expected,
                &CBORTokenizer::get_int32(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DONE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips_int32_min_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeInt32TestRoundtripsInt32MinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RoundtripsInt32Min".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                193,
            ),
            UniquePtrEncodeDecodeInt32TestRoundtripsInt32MinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeInt32TestRoundtripsInt32MinTest>>(TestFactoryImplVtable::<EncodeDecodeInt32TestRoundtripsInt32MinTest>::new_encode_decode_int32_test_roundtrips_int32_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32TestRoundtripsInt32MinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32TestRoundtripsInt32MinTestVtable {
        destroy: EncodeDecodeInt32TestRoundtripsInt32MinTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeInt32TestRoundtripsInt32MinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeInt32TestRoundtripsInt32MinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestCantRoundtripUint32Test {
    pub base: Test,
}

impl EncodeDecodeInt32TestCantRoundtripUint32Test {
    pub unsafe fn test_body(this: *mut Self) {
        // 0xdeadbeef is a value which does not fit below
        // std::numerical_limits<int32_t>::max(), so we can't encode
        // it with encode_int32. However, CBOR does support this, so we
        // encode it here manually with the internal routine, just to observe
        // that it's considered an invalid int32 by CBORTokenizer.
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        write_token_start(MajorType::UNSIGNED, 0xdeadbeef, &raw mut encoded);
        // 1 for initial byte, 4 for the uint32.
        // first three bits: major type = 0;
        // remaining five bits: additional info = 26, indicating payload is uint32.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(array<u8, 5>);
                rt::temp!(t_2, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_3.p(), {
                    elements_are_array::<array<u8, 5>>(t_2.p(), {
                        t = array::<u8, 5> { __elems: [26, 0xde, 0xad, 0xbe, 0xef] };
                        &raw const t
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_3.live(), c"encoded".as_ptr(), &raw const encoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Now try to decode; we treat this as an invalid INT32.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        // 0xdeadbeef is > std::numerical_limits<int32_t>::max().
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::ERROR_VALUE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::ERROR_VALUE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_INVALID_INT32, 0);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"tokenizer.Status()".as_ptr(),
                    &CBORTokenizer::status(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_DECODE_INT32_TEST_CANT_ROUNDTRIP_UINT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_cant_roundtrip_uint32_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_CANT_ROUNDTRIP_UINT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeInt32TestCantRoundtripUint32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CantRoundtripUint32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                217,
            ),
            UniquePtrEncodeDecodeInt32TestCantRoundtripUint32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeInt32TestCantRoundtripUint32Test>>(TestFactoryImplVtable::<EncodeDecodeInt32TestCantRoundtripUint32Test>::new_encode_decode_int32_test_cant_roundtrip_uint32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32TestCantRoundtripUint32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_INT32_TEST_CANT_ROUNDTRIP_UINT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32TestCantRoundtripUint32TestVtable {
        destroy: EncodeDecodeInt32TestCantRoundtripUint32Test::destroy,
        delete: |p0| unsafe {
            EncodeDecodeInt32TestCantRoundtripUint32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeInt32TestCantRoundtripUint32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestDecodeErrorCasesTest {
    pub base: Test,
}

impl EncodeDecodeInt32TestDecodeErrorCasesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(tests, VectorTestCase);
        {
            rt::temp!(t, [EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase; 6]);
            let a = t.p() as *mut EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase;
            let t_2: [u8; 1] = [24];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*a).data,
                initializer_list::<u8> { __begin: &raw const t_2 as *const u8, __size: 1 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*a).msg,
                c"additional info = 24 would require 1 byte of payload (but it's 0)".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let v = a.add(1);
            let t_3: [u8; 4] = [27, 0xaa, 0xbb, 0xcc];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v).data,
                initializer_list::<u8> { __begin: &raw const t_3 as *const u8, __size: 4 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v).msg,
                c"additional info = 27 would require 8 bytes of payload (but it's 3)".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let v_2 = a.add(2);
            let t_4: [u8; 1] = [29];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_2).data,
                initializer_list::<u8> { __begin: &raw const t_4 as *const u8, __size: 1 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v_2).msg,
                c"additional info = 29 isn't recognized".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let v_3 = a.add(3);
            let t_5: [u8; 9] = [(1 << 5) | 27, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_3).data,
                initializer_list::<u8> { __begin: &raw const t_5 as *const u8, __size: 9 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v_3).msg,
                c"Max UINT64 payload is outside the allowed range".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let v_4 = a.add(4);
            let t_6: [u8; 5] = [(1 << 5) | 26, 0xff, 0xff, 0xff, 0xff];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_4).data,
                initializer_list::<u8> { __begin: &raw const t_6 as *const u8, __size: 5 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v_4).msg,
                c"Max UINT32 payload is outside the allowed range".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let v_5 = a.add(5);
            let t_7: [u8; 5] = [(1 << 5) | 26, 0x80, 0, 0, 0];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_5).data,
                initializer_list::<u8> { __begin: &raw const t_7 as *const u8, __size: 5 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v_5).msg,
                c"UINT32 payload w/ high bit set is outside the allowed range".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            VectorTestCase::construct_from_initializer_list_initializer_list(
                tests,
                initializer_list::<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase> {
                    __begin: t.live() as *const EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase,
                    __size: 6,
                },
            );
        }
        let _tests = rt::guard(tests);
        for test in rt::each(VectorTestCase::begin(tests).__i, VectorTestCase::end(tests).__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                    260,
                    &raw const (*test).msg
                )
            );
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const (*test).data)));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::ERROR_VALUE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &CBORTokenTag::ERROR_VALUE,
                    &CBORTokenizer::token_tag(tokenizer),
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            262,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is(t.p(), Error::CBOR_INVALID_INT32, 0);
                        t.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                        &raw mut gtest_ar,
                        t_2.live(),
                        c"tokenizer.Status()".as_ptr(),
                        &CBORTokenizer::status(tokenizer),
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            263,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static ENCODE_DECODE_INT32_TEST_DECODE_ERROR_CASES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_decode_error_cases_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_DECODE_ERROR_CASES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeInt32TestDecodeErrorCasesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DecodeErrorCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                239,
            ),
            UniquePtrEncodeDecodeInt32TestDecodeErrorCasesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeInt32TestDecodeErrorCasesTest>>(TestFactoryImplVtable::<EncodeDecodeInt32TestDecodeErrorCasesTest>::new_encode_decode_int32_test_decode_error_cases_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase {
    pub data: VectorWasmType,
    pub msg: basic_string<i8>,
}

impl EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorWasmType::construct_copy_vector(&raw mut (*this).data, &raw const (*p1).data);
        <basic_string<i8>>::construct_copy(&raw mut (*this).msg, &raw const (*p1).msg);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).msg);
        VectorWasmType::destroy(&raw mut (*this).data);
    }
}

impl rt::Destroy for EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase) {
        EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase::destroy(this)
    }
}

impl EncodeDecodeInt32TestDecodeErrorCasesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_INT32_TEST_DECODE_ERROR_CASES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32TestDecodeErrorCasesTestVtable {
        destroy: EncodeDecodeInt32TestDecodeErrorCasesTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeInt32TestDecodeErrorCasesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeInt32TestDecodeErrorCasesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl
    ConstructCopy<
        *const EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase::construct_copy(this, p1)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtripsMinus24Test {
    pub base: Test,
}

impl EncodeDecodeInt32TestRoundtripsMinus24Test {
    pub unsafe fn test_body(this: *mut Self) {
        // This roundtrips the int32_t value -24 through the pair of encode_int32 /
        // CBORTokenizer; this is interesting since -24 is encoded as
        // a single byte as NEGATIVE, and it tests the specific encoding
        // (note how for unsigned the single byte covers values up to 23).
        // Additional examples are covered in RoundtripsAdditionalExamples.
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_int32(-24, &raw mut encoded);
        // first three bits: major type = 1; remaining five bits: additional info =
        // value 23.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(array<u8, 1>);
                rt::temp!(t_2, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_3.p(), {
                    elements_are_array::<array<u8, 1>>(t_2.p(), {
                        t = array::<u8, 1> { __elems: [(1 << 5) | 23] };
                        &raw const t
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_3.live(), c"encoded".as_ptr(), &raw const encoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        277,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::INT32".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::INT32,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-24".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &-24,
                &CBORTokenizer::get_int32(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        282,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DONE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        284,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_MINUS24_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips_minus24_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_MINUS24_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeInt32TestRoundtripsMinus24Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RoundtripsMinus24".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                267,
            ),
            UniquePtrEncodeDecodeInt32TestRoundtripsMinus24Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeInt32TestRoundtripsMinus24Test>>(TestFactoryImplVtable::<EncodeDecodeInt32TestRoundtripsMinus24Test>::new_encode_decode_int32_test_roundtrips_minus24_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32TestRoundtripsMinus24Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_MINUS24_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32TestRoundtripsMinus24TestVtable {
        destroy: EncodeDecodeInt32TestRoundtripsMinus24Test::destroy,
        delete: |p0| unsafe {
            EncodeDecodeInt32TestRoundtripsMinus24Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeInt32TestRoundtripsMinus24Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest {
    pub base: Test,
}

impl EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            examples = VectorI32Allocator::construct_from_initializer_list(initializer_list::<i32> {
                __begin: &[-1i32, -10, -24, -25, -300, -30000, -300 * 1000, -1000 * 1000, -1000 * 1000 * 1000, i32::MIN]
                    as *const [i32; 10] as *const i32,
                __size: 10
            })
        );
        for example in rt::values(VectorI32Allocator::begin(examples).__i, VectorI32Allocator::end(examples).__i) {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                ScopedTrace::construct_string(
                    gtest_trace,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                    299,
                    {
                        add_move_move(
                            t_3.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"example ".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            {
                                to_string(t_2.p(), example);
                                t_2.live()
                            },
                        );
                        t_3.live()
                    },
                );
            }
            let _gtest_trace = rt::guard(gtest_trace);
            rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
            encode_int32(example, &raw mut encoded);
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::INT32".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &CBORTokenTag::INT32,
                    &CBORTokenizer::token_tag(tokenizer),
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            303,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"example".as_ptr(),
                    c"tokenizer.GetInt32()".as_ptr(),
                    &raw const example,
                    &CBORTokenizer::get_int32(tokenizer),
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            304,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            CBORTokenizer::next(tokenizer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::DONE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &CBORTokenTag::DONE,
                    &CBORTokenizer::token_tag(tokenizer),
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            306,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_ADDITIONAL_NEGATIVE_EXAMPLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips_additional_negative_examples_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_ADDITIONAL_NEGATIVE_EXAMPLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RoundtripsAdditionalNegativeExamples".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    287,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                287,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                287,
            ),
            UniquePtrEncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest>,
                >(TestFactoryImplVtable::<
                    EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest,
                >::new_encode_decode_int32_test_roundtrips_additional_negative_examples_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_ADDITIONAL_NEGATIVE_EXAMPLES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTestVtable {
        destroy: EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

///
/// encode_string16 / CBORTokenTag::STRING16
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16TestRoundtripsEmptyTest {
    pub base: Test,
}

impl EncodeDecodeString16TestRoundtripsEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This roundtrips the empty utf16 string through the pair of encode_string16 /
        // CBORTokenizer.
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_string16(span::<u16, *const u16>::new(), &raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"encoded.size()".as_ptr(),
                &1,
                &VectorWasmType::size(&raw const encoded),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // first three bits: major type = 2; remaining five bits: additional info =
        // size 0.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"2 << 5".as_ptr(),
                c"encoded[0]".as_ptr(),
                &(2 << 5),
                VectorWasmType::index(&raw mut encoded, 0),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING16".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::STRING16,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let decoded_string16_wirerep = CBORTokenizer::get_string16_wire_rep(tokenizer);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(decoded_string16_wirerep.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        327,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"decoded_string16_wirerep.empty()".as_ptr(),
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
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DONE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        329,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_string16_test_roundtrips_empty_test_test_info() {
    *ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeString16TestRoundtripsEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeString16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RoundtripsEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    313,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                313,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                313,
            ),
            UniquePtrEncodeDecodeString16TestRoundtripsEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeString16TestRoundtripsEmptyTest>>(TestFactoryImplVtable::<EncodeDecodeString16TestRoundtripsEmptyTest>::new_encode_decode_string16_test_roundtrips_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeString16TestRoundtripsEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
        //
        // encode_string16 / CBORTokenTag::STRING16
        //
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeString16TestRoundtripsEmptyTestVtable {
        destroy: EncodeDecodeString16TestRoundtripsEmptyTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeString16TestRoundtripsEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeString16TestRoundtripsEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// On the wire, we STRING16 is encoded as little endian (least
/// significant byte first). The host may or may not be little endian,
/// so this routine follows the advice in
/// https://commandcenter.blogspot.com/2012/04/byte-order-fallacy.html.
pub unsafe fn string16_wire_rep_to_host(ret: *mut VectorU16Allocator, in_: span<u8, *const u8>) {
    // must be even number of bytes.
    let _cmp = cmp_eq_impl_u32(in_.size() & 1, 0);
    rt::check!(_cmp, v8_fatal, c"in.size() & 1 == 0u");
    *ret = VectorU16Allocator::new();
    let _host_out = rt::guard(ret);
    let mut ii: usize = 0;
    while ii < in_.size() {
        VectorU16Allocator::push_back_move_move(ret, ((*in_.index(ii + 1) as u16) << 8) | *in_.index(ii) as u16);
        ii = ii.wrapping_add(2);
    }
    core::mem::forget(_host_out);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16TestRoundtripsHelloWorldTest {
    pub base: Test,
}

impl EncodeDecodeString16TestRoundtripsHelloWorldTest {
    pub unsafe fn test_body(this: *mut Self) {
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
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_string16(span::<u16, *const u16>::from_array_2::<10>(&raw mut msg), &raw mut encoded);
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
                rt::temp!(t, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_2.p(), {
                    elements_are_array::<array<u8, 21>>(t.p(), &raw const encoded_expected);
                    t.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_2.live(), c"encoded".as_ptr(), &raw const encoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Now decode to complete the roundtrip.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING16".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::STRING16,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        364,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(
            VectorU16Allocator,
            decoded = string16_wire_rep_to_host(CBORTokenizer::get_string16_wire_rep(tokenizer))
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, ElementsAreArrayMatcher<u16>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u16>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u16>>(t_2.p(), {
                    elements_are_array_2::<array<u16, 10>>(t.p(), &raw const msg);
                    t.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u16>>::call::<
                    VectorU16Allocator,
                    ElementsAreArrayMatcher<u16>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_2.live(), c"decoded".as_ptr(), decoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DONE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // For bonus points, we look at the decoded message in UTF8 as well so we can
        // easily see it on the terminal screen.
        rt::object!(basic_string<i8>, utf8_decoded = utf16_to_utf8(span_from_vector::<u16>(decoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 13], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"Hello, 🌎.\"".as_ptr(),
                c"utf8_decoded".as_ptr(),
                c"Hello, 🌎.".as_ptr() as *const [i8; 13],
                utf8_decoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        374,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_encode_decode_string16_test_roundtrips_hello_world_test_test_info() {
    *ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeString16TestRoundtripsHelloWorldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeString16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RoundtripsHelloWorld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    345,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                345,
            ),
            UniquePtrEncodeDecodeString16TestRoundtripsHelloWorldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeString16TestRoundtripsHelloWorldTest>>(TestFactoryImplVtable::<EncodeDecodeString16TestRoundtripsHelloWorldTest>::new_encode_decode_string16_test_roundtrips_hello_world_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeString16TestRoundtripsHelloWorldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeString16TestRoundtripsHelloWorldTestVtable {
        destroy: EncodeDecodeString16TestRoundtripsHelloWorldTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeString16TestRoundtripsHelloWorldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeString16TestRoundtripsHelloWorldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16TestRoundtrips500Test {
    pub base: Test,
}

impl EncodeDecodeString16TestRoundtrips500Test {
    pub unsafe fn test_body(this: *mut Self) {
        // We roundtrip a message that has 250 16 bit values. Each of these are just
        // set to their index. 250 is interesting because the cbor spec uses a
        // BYTE_STRING of length 500 for one of their examples of how to encode the
        // start of it (section 2.1) so it's easy for us to look at the first three
        // bytes closely.
        rt::scoped!(VectorU16Allocator, two_fifty = VectorU16Allocator::new());
        let mut ii: u16 = 0;
        while ii < 250 {
            VectorU16Allocator::push_back(&raw mut two_fifty, ii);
            ii = ii.wrapping_add(1);
        }
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_string16(span::<u16, *const u16>::from_r_vector_ref(&raw mut two_fifty), &raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u + 250u * 2".as_ptr(),
                c"encoded.size()".as_ptr(),
                &(3 + 250 * 2),
                &VectorWasmType::size(&raw const encoded),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Now check the first three bytes:
        // Major type: 2 (BYTE_STRING)
        // Additional information: 25, indicating size is represented by 2 bytes.
        // Bytes 1 and 2 encode 500 (0x01f4).
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"2 << 5 | 25".as_ptr(),
                c"encoded[0]".as_ptr(),
                &((2 << 5) | 25),
                VectorWasmType::index(&raw mut encoded, 0),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        393,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0x01".as_ptr(),
                c"encoded[1]".as_ptr(),
                &1,
                VectorWasmType::index(&raw mut encoded, 1),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        394,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0xf4".as_ptr(),
                c"encoded[2]".as_ptr(),
                &0xf4,
                VectorWasmType::index(&raw mut encoded, 2),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        395,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Now decode to complete the roundtrip.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING16".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::STRING16,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        399,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(
            VectorU16Allocator,
            decoded = string16_wire_rep_to_host(CBORTokenizer::get_string16_wire_rep(tokenizer))
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, ElementsAreArrayMatcher<u16>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u16>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u16>>(t_2.p(), {
                    elements_are_array_2::<VectorU16Allocator>(t.p(), &raw const two_fifty);
                    t.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u16>>::call::<
                    VectorU16Allocator,
                    ElementsAreArrayMatcher<u16>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_2.live(), c"decoded".as_ptr(), decoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DONE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS500_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_string16_test_roundtrips500_test_test_info() {
    *ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS500_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeString16TestRoundtrips500Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeString16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Roundtrips500".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    377,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                377,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                377,
            ),
            UniquePtrEncodeDecodeString16TestRoundtrips500Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeString16TestRoundtrips500Test>>(TestFactoryImplVtable::<EncodeDecodeString16TestRoundtrips500Test>::new_encode_decode_string16_test_roundtrips500_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeString16TestRoundtrips500Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS500_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeString16TestRoundtrips500TestVtable {
        destroy: EncodeDecodeString16TestRoundtrips500Test::destroy,
        delete: |p0| unsafe {
            EncodeDecodeString16TestRoundtrips500Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeString16TestRoundtrips500Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16TestErrorCasesTest {
    pub base: Test,
}

impl EncodeDecodeString16TestErrorCasesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(tests, VectorTestCase_4);
        {
            rt::temp!(t, [EncodeDecodeString16TestErrorCasesTestTestBodyTestCase; 4]);
            let a_2 = t.p() as *mut EncodeDecodeString16TestErrorCasesTestTestBodyTestCase;
            let t_2: [u8; 2] = [(2 << 5) | 1, b'a'];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*a_2).data,
                initializer_list::<u8> { __begin: &raw const t_2 as *const u8, __size: 2 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*a_2).msg,
                c"length must be divisible by 2 (but it's 1)".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let v = a_2.add(1);
            let t_3: [u8; 1] = [(2 << 5) | 29];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v).data,
                initializer_list::<u8> { __begin: &raw const t_3 as *const u8, __size: 1 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v).msg,
                c"additional info = 29 isn't recognized".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let v_2 = a_2.add(2);
            let t_4: [u8; 9] = [(2 << 5) | 9, 1, 2, 3, 4, 5, 6, 7, 8];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_2).data,
                initializer_list::<u8> { __begin: &raw const t_4 as *const u8, __size: 9 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v_2).msg,
                c"length (9) points just past the end of the test case".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let v_3 = a_2.add(3);
            let t_5: [u8; 12] = [(2 << 5) | 27, 0x80, 0, 0, 0, 0, 0, 0, 0, b'a', b'b', b'c'];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_3).data,
                initializer_list::<u8> { __begin: &raw const t_5 as *const u8, __size: 12 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v_3).msg,
                c"large length pointing past the end of the test case".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            VectorTestCase_4::construct_from_initializer_list_initializer_list(
                tests,
                initializer_list::<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase> {
                    __begin: t.live() as *const EncodeDecodeString16TestErrorCasesTestTestBodyTestCase,
                    __size: 4,
                },
            );
        }
        let _tests = rt::guard(tests);
        for test in rt::each(VectorTestCase_4::begin(tests).__i, VectorTestCase_4::end(tests).__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                    422,
                    &raw const (*test).msg
                )
            );
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const (*test).data)));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::ERROR_VALUE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &CBORTokenTag::ERROR_VALUE,
                    &CBORTokenizer::token_tag(tokenizer),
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            424,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is(t.p(), Error::CBOR_INVALID_STRING16, 0);
                        t.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                        &raw mut gtest_ar,
                        t_2.live(),
                        c"tokenizer.Status()".as_ptr(),
                        &CBORTokenizer::status(tokenizer),
                    );
                }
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            425,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a_2);
                    }
                }
            }
        }
    }
}

pub static ENCODE_DECODE_STRING16_TEST_ERROR_CASES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_string16_test_error_cases_test_test_info() {
    *ENCODE_DECODE_STRING16_TEST_ERROR_CASES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeString16TestErrorCasesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeString16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ErrorCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    407,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                407,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                407,
            ),
            UniquePtrEncodeDecodeString16TestErrorCasesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeString16TestErrorCasesTest>>(TestFactoryImplVtable::<EncodeDecodeString16TestErrorCasesTest>::new_encode_decode_string16_test_error_cases_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16TestErrorCasesTestTestBodyTestCase {
    pub data: VectorWasmType,
    pub msg: basic_string<i8>,
}

impl EncodeDecodeString16TestErrorCasesTestTestBodyTestCase {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorWasmType::construct_copy_vector(&raw mut (*this).data, &raw const (*p1).data);
        <basic_string<i8>>::construct_copy(&raw mut (*this).msg, &raw const (*p1).msg);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).msg);
        VectorWasmType::destroy(&raw mut (*this).data);
    }
}

impl rt::Destroy for EncodeDecodeString16TestErrorCasesTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut EncodeDecodeString16TestErrorCasesTestTestBodyTestCase) {
        EncodeDecodeString16TestErrorCasesTestTestBodyTestCase::destroy(this)
    }
}

impl EncodeDecodeString16TestErrorCasesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_STRING16_TEST_ERROR_CASES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeString16TestErrorCasesTestVtable {
        destroy: EncodeDecodeString16TestErrorCasesTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeString16TestErrorCasesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeString16TestErrorCasesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl
    ConstructCopy<
        *const EncodeDecodeString16TestErrorCasesTestTestBodyTestCase,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for EncodeDecodeString16TestErrorCasesTestTestBodyTestCase
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        EncodeDecodeString16TestErrorCasesTestTestBodyTestCase::construct_copy(this, p1)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for EncodeDecodeString16TestErrorCasesTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { EncodeDecodeString16TestErrorCasesTestTestBodyTestCase::destroy(this) }
}

///
/// encode_string8 / CBORTokenTag::STRING8
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString8TestRoundtripsHelloWorldTest {
    pub base: Test,
}

impl EncodeDecodeString8TestRoundtripsHelloWorldTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This roundtrips the hello world message which is given here in utf8
        // characters. 🌎 is a four byte utf8 character.
        rt::object!(
            basic_string<i8>,
            utf8_msg = <basic_string<i8>>::construct_with_s(c"Hello, 🌎.".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        rt::object!(
            msg = VectorWasmType::construct_with_first_first_i8(
                <basic_string<i8>>::begin(utf8_msg),
                <basic_string<i8>>::end(utf8_msg)
            )
        );
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_string8(span_from_string(utf8_msg), &raw mut encoded);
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
                rt::temp!(t, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_2.p(), {
                    elements_are_array::<array<u8, 13>>(t.p(), &raw const encoded_expected);
                    t.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_2.live(), c"encoded".as_ptr(), &raw const encoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        446,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Now decode to complete the roundtrip.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING8".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::STRING8,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        450,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(
            VectorWasmType,
            decoded = VectorWasmType::construct_with_first_first_5::<__wrap_iter<*const u8>>(
                CBORTokenizer::get_string8(tokenizer).begin(),
                CBORTokenizer::get_string8(tokenizer).end()
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_2.p(), {
                    elements_are_array::<VectorWasmType>(t.p(), msg);
                    t.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_2.live(), c"decoded".as_ptr(), decoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DONE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        455,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_DECODE_STRING8_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_encode_decode_string8_test_roundtrips_hello_world_test_test_info() {
    *ENCODE_DECODE_STRING8_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeString8TestRoundtripsHelloWorldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeString8Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RoundtripsHelloWorld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                432,
            ),
            UniquePtrEncodeDecodeString8TestRoundtripsHelloWorldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeString8TestRoundtripsHelloWorldTest>>(TestFactoryImplVtable::<EncodeDecodeString8TestRoundtripsHelloWorldTest>::new_encode_decode_string8_test_roundtrips_hello_world_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeString8TestRoundtripsHelloWorldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_STRING8_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_VTABLE.0.0.slots as *const rt::Table;
        //
        // encode_string8 / CBORTokenTag::STRING8
        //
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeString8TestRoundtripsHelloWorldTestVtable {
        destroy: EncodeDecodeString8TestRoundtripsHelloWorldTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeString8TestRoundtripsHelloWorldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeString8TestRoundtripsHelloWorldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString8TestErrorCasesTest {
    pub base: Test,
}

impl EncodeDecodeString8TestErrorCasesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(tests, VectorTestCase_2);
        {
            rt::temp!(t, [EncodeDecodeString8TestErrorCasesTestTestBodyTestCase; 3]);
            let a_2 = t.p() as *mut EncodeDecodeString8TestErrorCasesTestTestBodyTestCase;
            let t_2: [u8; 1] = [(3 << 5) | 29];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*a_2).data,
                initializer_list::<u8> { __begin: &raw const t_2 as *const u8, __size: 1 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*a_2).msg,
                c"additional info = 29 isn't recognized".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let v = a_2.add(1);
            let t_3: [u8; 9] = [(3 << 5) | 9, 1, 2, 3, 4, 5, 6, 7, 8];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v).data,
                initializer_list::<u8> { __begin: &raw const t_3 as *const u8, __size: 9 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v).msg,
                c"length (9) points just past the end of the test case".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let v_2 = a_2.add(2);
            let t_4: [u8; 12] = [(3 << 5) | 27, 0x80, 0, 0, 0, 0, 0, 0, 0, b'a', b'b', b'c'];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_2).data,
                initializer_list::<u8> { __begin: &raw const t_4 as *const u8, __size: 12 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v_2).msg,
                c"large length pointing past the end of the test case".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            VectorTestCase_2::construct_from_initializer_list_initializer_list(
                tests,
                initializer_list::<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase> {
                    __begin: t.live() as *const EncodeDecodeString8TestErrorCasesTestTestBodyTestCase,
                    __size: 3,
                },
            );
        }
        let _tests = rt::guard(tests);
        for test in rt::each(VectorTestCase_2::begin(tests).__i, VectorTestCase_2::end(tests).__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                    471,
                    &raw const (*test).msg
                )
            );
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const (*test).data)));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::ERROR_VALUE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &CBORTokenTag::ERROR_VALUE,
                    &CBORTokenizer::token_tag(tokenizer),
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            473,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is(t.p(), Error::CBOR_INVALID_STRING8, 0);
                        t.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                        &raw mut gtest_ar,
                        t_2.live(),
                        c"tokenizer.Status()".as_ptr(),
                        &CBORTokenizer::status(tokenizer),
                    );
                }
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            474,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a_2);
                    }
                }
            }
        }
    }
}

pub static ENCODE_DECODE_STRING8_TEST_ERROR_CASES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_string8_test_error_cases_test_test_info() {
    *ENCODE_DECODE_STRING8_TEST_ERROR_CASES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeString8TestErrorCasesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeString8Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ErrorCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    458,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                458,
            ),
            UniquePtrEncodeDecodeString8TestErrorCasesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeString8TestErrorCasesTest>>(TestFactoryImplVtable::<EncodeDecodeString8TestErrorCasesTest>::new_encode_decode_string8_test_error_cases_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString8TestErrorCasesTestTestBodyTestCase {
    pub data: VectorWasmType,
    pub msg: basic_string<i8>,
}

impl EncodeDecodeString8TestErrorCasesTestTestBodyTestCase {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorWasmType::construct_copy_vector(&raw mut (*this).data, &raw const (*p1).data);
        <basic_string<i8>>::construct_copy(&raw mut (*this).msg, &raw const (*p1).msg);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).msg);
        VectorWasmType::destroy(&raw mut (*this).data);
    }
}

impl rt::Destroy for EncodeDecodeString8TestErrorCasesTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut EncodeDecodeString8TestErrorCasesTestTestBodyTestCase) {
        EncodeDecodeString8TestErrorCasesTestTestBodyTestCase::destroy(this)
    }
}

impl EncodeDecodeString8TestErrorCasesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ENCODE_DECODE_STRING8_TEST_ERROR_CASES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeString8TestErrorCasesTestVtable {
        destroy: EncodeDecodeString8TestErrorCasesTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeString8TestErrorCasesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeString8TestErrorCasesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl
    ConstructCopy<
        *const EncodeDecodeString8TestErrorCasesTestTestBodyTestCase,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for EncodeDecodeString8TestErrorCasesTestTestBodyTestCase
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        EncodeDecodeString8TestErrorCasesTestTestBodyTestCase::construct_copy(this, p1)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for EncodeDecodeString8TestErrorCasesTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { EncodeDecodeString8TestErrorCasesTestTestBodyTestCase::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeFromLatin1TestConvertsToUTF8IfNeededTest {
    pub base: Test,
}

impl EncodeFromLatin1TestConvertsToUTF8IfNeededTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(examples, VectorStringPairAllocatorString);
        {
            rt::temp!(t, [PairStringBasicStringConstStringBasicStringConst; 3]);
            let a = t.p() as *mut PairStringBasicStringConstStringBasicStringConst;
            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8_2::<14, 14>(
                a,
                rt::literal(b"Hello, world.\0"),
                rt::literal(b"Hello, world.\0"),
            );
            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8_2::<12, 13>(
                a.add(1),
                rt::literal(b"Above: \xdcber\0"),
                c"Above: Über".as_ptr() as *const [i8; 13],
            );
            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8_2::<45, 48>(
                a.add(2),
                rt::literal(b"\xa5 500 are about \xa3 3.50; a y with umlaut is \xff\0"),
                c"¥ 500 are about £ 3.50; a y with umlaut is ÿ".as_ptr() as *const [i8; 48],
            );
            VectorStringPairAllocatorString::construct_from_initializer_list_initializer_list(
                examples,
                initializer_list::<PairStringBasicStringConstStringBasicStringConst> {
                    __begin: t.live() as *const PairStringBasicStringConstStringBasicStringConst,
                    __size: 3,
                },
            );
        }
        let _examples = rt::guard(examples);
        for example in rt::each(
            VectorStringPairAllocatorString::begin(examples).__i,
            VectorStringPairAllocatorString::end(examples).__i,
        ) {
            let latin1 = &raw const (*example).first;
            let expected_utf8 = &raw const (*example).second;
            rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
            encode_from_latin1(span_from_string(latin1), &raw mut encoded);
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::STRING8".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &CBORTokenTag::STRING8,
                    &CBORTokenizer::token_tag(tokenizer),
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            493,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            rt::object!(
                VectorWasmType,
                decoded = VectorWasmType::construct_with_first_first_5::<__wrap_iter<*const u8>>(
                    CBORTokenizer::get_string8(tokenizer).begin(),
                    CBORTokenizer::get_string8(tokenizer).end()
                )
            );
            rt::object!(
                basic_string<i8>,
                decoded_str = <basic_string<i8>>::construct_with_first::<__wrap_iter<*mut u8>, ()>(
                    VectorWasmType::begin(decoded),
                    VectorWasmType::end(decoded),
                    rt::zeroed!(allocator<i8>)
                )
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, EqMatcher<basic_string<i8>>);
                    rt::temp!(t_3, PredicateFormatterFromMatcherString);
                    make_predicate_formatter_from_matcher_3::<EqMatcher<basic_string<i8>>>(t_3.p(), {
                        eq_string(t_2.p(), {
                            <basic_string<i8>>::construct_copy(t.p(), expected_utf8);
                            t.live()
                        });
                        t_2.live()
                    });
                    PredicateFormatterFromMatcherString::call_string::<false>(
                        &raw mut gtest_ar,
                        t_3.live(),
                        c"decoded_str".as_ptr(),
                        decoded_str,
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            497,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static ENCODE_FROM_LATIN1_TEST_CONVERTS_TO_UTF8_IF_NEEDED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_encode_from_latin1_test_converts_to_utf8_if_needed_test_test_info() {
    *ENCODE_FROM_LATIN1_TEST_CONVERTS_TO_UTF8_IF_NEEDED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeFromLatin1TestConvertsToUTF8IfNeededTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeFromLatin1Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConvertsToUTF8IfNeeded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    478,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                478,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                478,
            ),
            UniquePtrEncodeFromLatin1TestConvertsToUTF8IfNeededTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeFromLatin1TestConvertsToUTF8IfNeededTest>>(TestFactoryImplVtable::<EncodeFromLatin1TestConvertsToUTF8IfNeededTest>::new_encode_from_latin1_test_converts_to_utf8_if_needed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeFromLatin1TestConvertsToUTF8IfNeededTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_FROM_LATIN1_TEST_CONVERTS_TO_UTF8_IF_NEEDED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeFromLatin1TestConvertsToUTF8IfNeededTestVtable {
        destroy: EncodeFromLatin1TestConvertsToUTF8IfNeededTest::destroy,
        delete: |p0| unsafe {
            EncodeFromLatin1TestConvertsToUTF8IfNeededTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeFromLatin1TestConvertsToUTF8IfNeededTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeFromUTF16TestConvertsToUTF8IfEasyTest {
    pub base: Test,
}

impl EncodeFromUTF16TestConvertsToUTF8IfEasyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            ascii = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[b'e' as u16, b'a' as u16, b's' as u16, b'y' as u16] as *const [u16; 4] as *const u16,
                __size: 4
            })
        );
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_from_utf16(span::<u16, *const u16>::from_r_vector_ref(ascii), &raw mut encoded);
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING8".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::STRING8,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        507,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        rt::object!(
            VectorWasmType,
            decoded = VectorWasmType::construct_with_first_first_5::<__wrap_iter<*const u8>>(
                CBORTokenizer::get_string8(tokenizer).begin(),
                CBORTokenizer::get_string8(tokenizer).end()
            )
        );
        rt::object!(
            basic_string<i8>,
            decoded_str = <basic_string<i8>>::construct_with_first::<__wrap_iter<*mut u8>, ()>(
                VectorWasmType::begin(decoded),
                VectorWasmType::end(decoded),
                rt::zeroed!(allocator<i8>)
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<EqMatcher<*const i8>>::call_string::<false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<EqMatcher<*const i8>>(eq::<*const i8>(c"easy".as_ptr())),
                c"decoded_str".as_ptr(),
                decoded_str,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        511,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static ENCODE_FROM_UTF16_TEST_CONVERTS_TO_UTF8_IF_EASY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_from_utf16_test_converts_to_utf8_if_easy_test_test_info() {
    *ENCODE_FROM_UTF16_TEST_CONVERTS_TO_UTF8_IF_EASY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeFromUTF16TestConvertsToUTF8IfEasyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeFromUTF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConvertsToUTF8IfEasy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    501,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                501,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                501,
            ),
            UniquePtrEncodeFromUTF16TestConvertsToUTF8IfEasyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeFromUTF16TestConvertsToUTF8IfEasyTest>>(TestFactoryImplVtable::<EncodeFromUTF16TestConvertsToUTF8IfEasyTest>::new_encode_from_utf16_test_converts_to_utf8_if_easy_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeFromUTF16TestConvertsToUTF8IfEasyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_FROM_UTF16_TEST_CONVERTS_TO_UTF8_IF_EASY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeFromUTF16TestConvertsToUTF8IfEasyTestVtable {
        destroy: EncodeFromUTF16TestConvertsToUTF8IfEasyTest::destroy,
        delete: |p0| unsafe {
            EncodeFromUTF16TestConvertsToUTF8IfEasyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeFromUTF16TestConvertsToUTF8IfEasyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeFromUTF16TestEncodesAsString16IfNeededTest {
    pub base: Test,
}

impl EncodeFromUTF16TestEncodesAsString16IfNeededTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Since this message contains non-ASCII characters, the routine is
        // forced to encode as UTF16. We see this below by checking that the
        // token tag is STRING16.
        rt::object!(
            msg = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[
                    b'H' as u16,
                    b'e' as u16,
                    b'l' as u16,
                    b'l' as u16,
                    b'o' as u16,
                    b',' as u16,
                    b' ' as u16,
                    0xd83c,
                    0xdf0e,
                    b'.' as u16
                ] as *const [u16; 10] as *const u16,
                __size: 10
            })
        );
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_from_utf16(span::<u16, *const u16>::from_r_vector_ref(msg), &raw mut encoded);
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING16".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::STRING16,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        524,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(
            VectorU16Allocator,
            decoded = string16_wire_rep_to_host(CBORTokenizer::get_string16_wire_rep(tokenizer))
        );
        rt::object!(basic_string<i8>, utf8_decoded = utf16_to_utf8(span_from_vector::<u16>(decoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 13], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"Hello, 🌎.\"".as_ptr(),
                c"utf8_decoded".as_ptr(),
                c"Hello, 🌎.".as_ptr() as *const [i8; 13],
                utf8_decoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        528,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_FROM_UTF16_TEST_ENCODES_AS_STRING16_IF_NEEDED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_encode_from_utf16_test_encodes_as_string16_if_needed_test_test_info() {
    *ENCODE_FROM_UTF16_TEST_ENCODES_AS_STRING16_IF_NEEDED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeFromUTF16TestEncodesAsString16IfNeededTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeFromUTF16Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EncodesAsString16IfNeeded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    514,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                514,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                514,
            ),
            UniquePtrEncodeFromUTF16TestEncodesAsString16IfNeededTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeFromUTF16TestEncodesAsString16IfNeededTest>>(TestFactoryImplVtable::<EncodeFromUTF16TestEncodesAsString16IfNeededTest>::new_encode_from_utf16_test_encodes_as_string16_if_needed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeFromUTF16TestEncodesAsString16IfNeededTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_FROM_UTF16_TEST_ENCODES_AS_STRING16_IF_NEEDED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeFromUTF16TestEncodesAsString16IfNeededTestVtable {
        destroy: EncodeFromUTF16TestEncodesAsString16IfNeededTest::destroy,
        delete: |p0| unsafe {
            EncodeFromUTF16TestEncodesAsString16IfNeededTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeFromUTF16TestEncodesAsString16IfNeededTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

///
/// encode_binary / CBORTokenTag::BINARY
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeBinaryTestRoundtripsHelloWorldTest {
    pub base: Test,
}

impl EncodeDecodeBinaryTestRoundtripsHelloWorldTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            binary = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[b'H', b'e', b'l', b'l', b'o', b',', b' ', b'w', b'o', b'r', b'l', b'd', b'.']
                    as *const [u8; 13] as *const u8,
                __size: 13
            })
        );
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_binary(span::<u8, *const u8>::from_r_vector_ref(binary), &raw mut encoded);
        // So, on the wire we see that the binary blob travels unmodified.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(array<u8, 15>);
                rt::temp!(t_2, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_3.p(), {
                    elements_are_array::<array<u8, 15>>(t_2.p(), {
                        t = array::<u8, 15> {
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
                        &raw const t
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_3.live(), c"encoded".as_ptr(), &raw const encoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        545,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(VectorWasmType, decoded = VectorWasmType::new());
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::BINARY".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::BINARY,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        548,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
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
                    c"tokenizer.Status()".as_ptr(),
                    &CBORTokenizer::status(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        549,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_with_first_first_5::<__wrap_iter<*const u8>>(
                t.p(),
                CBORTokenizer::get_binary(tokenizer).begin(),
                CBORTokenizer::get_binary(tokenizer).end(),
            );
            VectorWasmType::assign_move(&raw mut decoded, t.live());
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_2.p(), {
                    elements_are_array::<VectorWasmType>(t.p(), binary);
                    t.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_2.live(), c"decoded".as_ptr(), &raw const decoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        552,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DONE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        554,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_DECODE_BINARY_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_encode_decode_binary_test_roundtrips_hello_world_test_test_info() {
    *ENCODE_DECODE_BINARY_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeBinaryTestRoundtripsHelloWorldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeBinaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RoundtripsHelloWorld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    534,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                534,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                534,
            ),
            UniquePtrEncodeDecodeBinaryTestRoundtripsHelloWorldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeBinaryTestRoundtripsHelloWorldTest>>(TestFactoryImplVtable::<EncodeDecodeBinaryTestRoundtripsHelloWorldTest>::new_encode_decode_binary_test_roundtrips_hello_world_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeBinaryTestRoundtripsHelloWorldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_BINARY_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_VTABLE.0.0.slots as *const rt::Table;
        //
        // encode_binary / CBORTokenTag::BINARY
        //
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeBinaryTestRoundtripsHelloWorldTestVtable {
        destroy: EncodeDecodeBinaryTestRoundtripsHelloWorldTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeBinaryTestRoundtripsHelloWorldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeBinaryTestRoundtripsHelloWorldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeBinaryTestErrorCasesTest {
    pub base: Test,
}

impl EncodeDecodeBinaryTestErrorCasesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(tests, VectorTestCase_3);
        {
            rt::temp!(t, [EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase; 1]);
            let a = t.p() as *mut EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase;
            let t_2: [u8; 10] = [
                /* tag 22 indicating base64 interpretation in JSON */ (6 << 5) | 22,
                /* BYTE_STRING (type 2), followed by 8 bytes length */ (2 << 5) | 27,
                0x80,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
            ];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*a).data,
                initializer_list::<u8> { __begin: &raw const t_2 as *const u8, __size: 10 },
            );
            <basic_string<i8>>::construct_with_s(
                &raw mut (*a).msg,
                c"large length pointing past the end of the test case".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            VectorTestCase_3::construct_from_initializer_list_initializer_list(
                tests,
                initializer_list::<EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase> {
                    __begin: t.live() as *const EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase,
                    __size: 1,
                },
            );
        }
        let _tests = rt::guard(tests);
        for test in rt::each(VectorTestCase_3::begin(tests).__i, VectorTestCase_3::end(tests).__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                    568,
                    &raw const (*test).msg
                )
            );
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const (*test).data)));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::ERROR_VALUE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &CBORTokenTag::ERROR_VALUE,
                    &CBORTokenizer::token_tag(tokenizer),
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            570,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is(t.p(), Error::CBOR_INVALID_BINARY, 0);
                        t.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                        &raw mut gtest_ar,
                        t_2.live(),
                        c"tokenizer.Status()".as_ptr(),
                        &CBORTokenizer::status(tokenizer),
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            571,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static ENCODE_DECODE_BINARY_TEST_ERROR_CASES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_binary_test_error_cases_test_test_info() {
    *ENCODE_DECODE_BINARY_TEST_ERROR_CASES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeBinaryTestErrorCasesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeBinaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ErrorCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                557,
            ),
            UniquePtrEncodeDecodeBinaryTestErrorCasesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeBinaryTestErrorCasesTest>>(TestFactoryImplVtable::<EncodeDecodeBinaryTestErrorCasesTest>::new_encode_decode_binary_test_error_cases_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase {
    pub data: VectorWasmType,
    pub msg: basic_string<i8>,
}

impl EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorWasmType::construct_copy_vector(&raw mut (*this).data, &raw const (*p1).data);
        <basic_string<i8>>::construct_copy(&raw mut (*this).msg, &raw const (*p1).msg);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).msg);
        VectorWasmType::destroy(&raw mut (*this).data);
    }
}

impl rt::Destroy for EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase) {
        EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase::destroy(this)
    }
}

impl EncodeDecodeBinaryTestErrorCasesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ENCODE_DECODE_BINARY_TEST_ERROR_CASES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeBinaryTestErrorCasesTestVtable {
        destroy: EncodeDecodeBinaryTestErrorCasesTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeBinaryTestErrorCasesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeBinaryTestErrorCasesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl
    ConstructCopy<
        *const EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase::construct_copy(this, p1)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase::destroy(this) }
}

///
/// encode_double / CBORTokenTag::DOUBLE
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest {
    pub base: Test,
}

impl EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest {
    pub unsafe fn test_body(this: *mut Self) {
        // https://en.wikipedia.org/wiki/Double-precision_floating-point_format
        // provides the example of a hex representation 3FD5 5555 5555 5555, which
        // approximates 1/3.

        let original_value: f64 = 1.0 / 3.0;
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        encode_double(original_value, &raw mut encoded);
        // first three bits: major type = 7; remaining five bits: additional info =
        // value 27. This is followed by 8 bytes of payload (which match Wikipedia).
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(array<u8, 9>);
                rt::temp!(t_2, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_3.p(), {
                    elements_are_array::<array<u8, 9>>(t_2.p(), {
                        t = array::<u8, 9> { __elems: [(7 << 5) | 27, 0x3f, 0xd5, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55] };
                        &raw const t
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_3.live(), c"encoded".as_ptr(), &raw const encoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        591,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Reverse direction: decode and compare with original value.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DOUBLE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DOUBLE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        595,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<FloatingEqMatcher>::call::<f64, FloatingEqMatcher, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<FloatingEqMatcher>(double_eq(original_value)),
                c"tokenizer.GetDouble()".as_ptr(),
                &CBORTokenizer::get_double(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        596,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DONE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        598,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_WIKIPEDIA_EXAMPLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_encode_decode_double_test_roundtrips_wikipedia_example_test_test_info() {
    *ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_WIKIPEDIA_EXAMPLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeDoubleTestRoundtripsWikipediaExampleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeDoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RoundtripsWikipediaExample".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    578,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                578,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                578,
            ),
            UniquePtrEncodeDecodeDoubleTestRoundtripsWikipediaExampleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest>>(TestFactoryImplVtable::<EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest>::new_encode_decode_double_test_roundtrips_wikipedia_example_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_WIKIPEDIA_EXAMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
        //
        // encode_double / CBORTokenTag::DOUBLE
        //
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeDoubleTestRoundtripsWikipediaExampleTestVtable {
        destroy: EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest {
    pub base: Test,
}

impl EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            examples = VectorF64Allocator::construct_from_initializer_list(initializer_list::<f64> {
                __begin: &[0.0f64, 1.0, -1.0, 3.1415, f64::MIN_POSITIVE, f64::MAX, f64::INFINITY, f64::NAN]
                    as *const [f64; 8] as *const f64,
                __size: 8
            })
        );
        for example in rt::values(VectorF64Allocator::begin(examples).__i, VectorF64Allocator::end(examples).__i) {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                ScopedTrace::construct_string(
                    gtest_trace,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                    611,
                    {
                        add_move_move(
                            t_3.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"example ".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            {
                                to_string_f64(t_2.p(), example);
                                t_2.live()
                            },
                        );
                        t_3.live()
                    },
                );
            }
            let _gtest_trace = rt::guard(gtest_trace);
            rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
            encode_double(example, &raw mut encoded);
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const encoded)));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::DOUBLE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &CBORTokenTag::DOUBLE,
                    &CBORTokenizer::token_tag(tokenizer),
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            615,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            if isnan_f64(example) {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(isnan_f64(CBORTokenizer::get_double(
                                tokenizer
                            ))),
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
                                    __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                                    __size: 55,
                                    _of: std::marker::PhantomData,
                                },
                                617,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"std::isnan(tokenizer.GetDouble())".as_ptr(),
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
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher::<FloatingEqMatcher>::call::<f64, FloatingEqMatcher, 0, ()>(
                        &raw mut gtest_ar,
                        &make_predicate_formatter_from_matcher_2::<FloatingEqMatcher>(double_eq(example)),
                        c"tokenizer.GetDouble()".as_ptr(),
                        &CBORTokenizer::get_double(tokenizer),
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
                                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                                619,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            CBORTokenizer::next(tokenizer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::DONE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &CBORTokenTag::DONE,
                    &CBORTokenizer::token_tag(tokenizer),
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            621,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_ADDITIONAL_EXAMPLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_encode_decode_double_test_roundtrips_additional_examples_test_test_info() {
    *ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_ADDITIONAL_EXAMPLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeDoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RoundtripsAdditionalExamples".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    601,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                601,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                601,
            ),
            UniquePtrEncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest>>(TestFactoryImplVtable::<EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest>::new_encode_decode_double_test_roundtrips_additional_examples_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_ADDITIONAL_EXAMPLES_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTestVtable {
        destroy: EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest {
    pub base: Test,
}

impl EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This encodes and decodes the following message, which has some nesting
        // and therefore envelopes.
        //  { "inner": { "foo" : "bar" } }
        // The decoding is done with the Tokenizer,
        // and we test both ::get_envelope_contents and get_envelope here.
        rt::scoped!(VectorWasmType, message = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut message);
        let pos_after_header = VectorWasmType::size(&raw const message);
        VectorWasmType::push_back_move_move_4(&raw mut message, encode_indefinite_length_map_start());
        encode_string8(span_from(c"inner".as_ptr()), &raw mut message);
        let pos_inside_inner = VectorWasmType::size(&raw const message);
        let mut inner_envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut inner_envelope, &raw mut message);
        let pos_inside_inner_contents = VectorWasmType::size(&raw const message);
        VectorWasmType::push_back_move_move_4(&raw mut message, encode_indefinite_length_map_start());
        encode_string8(span_from(c"foo".as_ptr()), &raw mut message);
        encode_string8(span_from(c"bar".as_ptr()), &raw mut message);
        VectorWasmType::push_back_move_move_4(&raw mut message, encode_stop());
        let pos_after_inner = VectorWasmType::size(&raw const message);
        EnvelopeEncoder::encode_stop(&raw mut inner_envelope, &raw mut message);
        VectorWasmType::push_back_move_move_4(&raw mut message, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut message);
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector::<u8>(&raw const message)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::ENVELOPE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::ENVELOPE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        651,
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
                c"message.size()".as_ptr(),
                c"tokenizer.GetEnvelope().size()".as_ptr(),
                &VectorWasmType::size(&raw const message),
                &CBORTokenizer::get_envelope(tokenizer).size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        652,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *const u8>(
                &raw mut gtest_ar,
                c"message.data()".as_ptr(),
                c"tokenizer.GetEnvelope().data()".as_ptr(),
                &VectorWasmType::data(&raw mut message),
                &CBORTokenizer::get_envelope(tokenizer).data(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        653,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *const u8>(
                &raw mut gtest_ar,
                c"message.data() + pos_after_header".as_ptr(),
                c"tokenizer.GetEnvelopeContents().data()".as_ptr(),
                &VectorWasmType::data(&raw mut message).add(pos_after_header),
                &CBORTokenizer::get_envelope_contents(tokenizer).data(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        655,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"message.size() - pos_after_header".as_ptr(),
                c"tokenizer.GetEnvelopeContents().size()".as_ptr(),
                &VectorWasmType::size(&raw const message).wrapping_sub(pos_after_header),
                &CBORTokenizer::get_envelope_contents(tokenizer).size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        657,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::enter_envelope(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::MAP_START".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::MAP_START,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        659,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING8".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::STRING8,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        661,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 6], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"inner\"".as_ptr(),
                    c"std::string(tokenizer.GetString8().begin(), tokenizer.GetString8().end())".as_ptr(),
                    rt::literal(b"inner\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            CBORTokenizer::get_string8(tokenizer).begin(),
                            CBORTokenizer::get_string8(tokenizer).end(),
                            rt::zeroed!(allocator<i8>),
                        );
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        663,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::ENVELOPE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::ENVELOPE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        665,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *const u8>(
                &raw mut gtest_ar,
                c"message.data() + pos_inside_inner".as_ptr(),
                c"tokenizer.GetEnvelope().data()".as_ptr(),
                &VectorWasmType::data(&raw mut message).add(pos_inside_inner),
                &CBORTokenizer::get_envelope(tokenizer).data(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        666,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"pos_after_inner - pos_inside_inner".as_ptr(),
                c"tokenizer.GetEnvelope().size()".as_ptr(),
                &pos_after_inner.wrapping_sub(pos_inside_inner),
                &CBORTokenizer::get_envelope(tokenizer).size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        667,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *const u8>(
                &raw mut gtest_ar,
                c"message.data() + pos_inside_inner_contents".as_ptr(),
                c"tokenizer.GetEnvelopeContents().data()".as_ptr(),
                &VectorWasmType::data(&raw mut message).add(pos_inside_inner_contents),
                &CBORTokenizer::get_envelope_contents(tokenizer).data(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        669,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"pos_after_inner - pos_inside_inner_contents".as_ptr(),
                c"tokenizer.GetEnvelopeContents().size()".as_ptr(),
                &pos_after_inner.wrapping_sub(pos_inside_inner_contents),
                &CBORTokenizer::get_envelope_contents(tokenizer).size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        671,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::enter_envelope(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::MAP_START".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::MAP_START,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        673,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING8".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::STRING8,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        675,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 4], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"foo\"".as_ptr(),
                    c"std::string(tokenizer.GetString8().begin(), tokenizer.GetString8().end())".as_ptr(),
                    rt::literal(b"foo\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            CBORTokenizer::get_string8(tokenizer).begin(),
                            CBORTokenizer::get_string8(tokenizer).end(),
                            rt::zeroed!(allocator<i8>),
                        );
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        677,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING8".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::STRING8,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        679,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 4], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"bar\"".as_ptr(),
                    c"std::string(tokenizer.GetString8().begin(), tokenizer.GetString8().end())".as_ptr(),
                    rt::literal(b"bar\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            CBORTokenizer::get_string8(tokenizer).begin(),
                            CBORTokenizer::get_string8(tokenizer).end(),
                            rt::zeroed!(allocator<i8>),
                        );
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        681,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::STOP".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::STOP,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        683,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::STOP".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::STOP,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        685,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        CBORTokenizer::next(tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::DONE,
                &CBORTokenizer::token_tag(tokenizer),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        687,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static ENCODE_DECODE_ENVELOPES_TEST_MESSAGE_WITH_NESTING_AND_ENVELOPE_CONTENTS_ACCESS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_envelopes_test_message_with_nesting_and_envelope_contents_access_test_test_info() {
    *ENCODE_DECODE_ENVELOPES_TEST_MESSAGE_WITH_NESTING_AND_ENVELOPE_CONTENTS_ACCESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EncodeDecodeEnvelopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MessageWithNestingAndEnvelopeContentsAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    625,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                625,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                625,
            ),
            UniquePtrEncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest>>(TestFactoryImplVtable::<EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest>::new_encode_decode_envelopes_test_message_with_nesting_and_envelope_contents_access_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENCODE_DECODE_ENVELOPES_TEST_MESSAGE_WITH_NESTING_AND_ENVELOPE_CONTENTS_ACCESS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTestVtable {
        destroy: EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest::destroy,
        delete: |p0| unsafe {
            EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl JSONToCBOREncoderTestSevenBitStringsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // When a string can be represented as 7 bit ASCII, the encoder will use the
        // STRING (major Type 3) type, so the actual characters end up as bytes on the
        // wire.
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, encoder = new_cbor_encoder(&raw mut encoded, &raw mut status));
        rt::object!(
            utf16 = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[b'f' as u16, b'o' as u16, b'o' as u16] as *const [u16; 3] as *const u16,
                __size: 3
            })
        );
        let object = encoder.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_string16)(
            object,
            span::<u16, *const u16>::from_r_vector_ref(utf16),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        703,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Here we assert that indeed, seven bit strings are represented as
        // bytes on the wire, "foo" is just "foo".
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(array<u8, 4>);
                rt::temp!(t_2, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_3.p(), {
                    elements_are_array::<array<u8, 4>>(t_2.p(), {
                        t = array::<u8, 4> { __elems: [(3 << 5) | 3, b'f', b'o', b'o'] };
                        &raw const t
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_3.live(), c"encoded".as_ptr(), &raw const encoded);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                // major type 3
                // length
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        708,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_TO_CBOR_ENCODER_TEST_SEVEN_BIT_STRINGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_to_cbor_encoder_test_seven_bit_strings_test_test_info() {
    *JSON_TO_CBOR_ENCODER_TEST_SEVEN_BIT_STRINGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSONToCBOREncoderTestSevenBitStringsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSONToCBOREncoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SevenBitStrings".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    694,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                694,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                694,
            ),
            UniquePtrJSONToCBOREncoderTestSevenBitStringsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSONToCBOREncoderTestSevenBitStringsTest>>(TestFactoryImplVtable::<JSONToCBOREncoderTestSevenBitStringsTest>::new_json_to_cbor_encoder_test_seven_bit_strings_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSONToCBOREncoderTestSevenBitStringsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const JSON_TO_CBOR_ENCODER_TEST_SEVEN_BIT_STRINGS_TEST_VTABLE.0.0.slots as *const rt::Table;
        // =============================================================================
        // cbor::new_cbor_encoder - for encoding from a streaming parser
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: JSONToCBOREncoderTestSevenBitStringsTestVtable {
        destroy: JSONToCBOREncoderTestSevenBitStringsTest::destroy,
        delete: |p0| unsafe {
            JSONToCBOREncoderTestSevenBitStringsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSONToCBOREncoderTestSevenBitStringsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonCborRoundtripEncodingDecodingTest {
    pub base: Test,
}

impl JsonCborRoundtripEncodingDecodingTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Hits all the cases except binary and error in ParserHandler, first
        // parsing a JSON message into CBOR, then parsing it back from CBOR into JSON.
        rt::object!(basic_string<i8>, json = <basic_string<i8>>::construct_with_s(c"{\"string\":\"Hello, \\ud83c\\udf0e.\",\"double\":3.1415,\"int\":1,\"negative int\":-1,\"bool\":true,\"null\":null,\"array\":[1,2,3]}".as_ptr(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, encoder = new_cbor_encoder(&raw mut encoded, &raw mut status));
        let ascii_in = span_from_string(json);
        parse_json(ascii_in, encoder.get());
        rt::object!(
            expected = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    0xd8u8, /* envelope */ 0x18, /* byte string with 32 bit length */ 0x5a, 0, 0, 0,
                    /* length is 95 bytes */ 95
                ] as *const [u8; 7] as *const u8,
                __size: 7
            })
        );
        VectorWasmType::push_back_move_move_4(expected, 0xbf); // indef length map start
        encode_string8(span_from(c"string".as_ptr()), expected);
        // This is followed by the encoded string for "Hello, 🌎."
        // So, it's the same bytes that we tested above in
        // EncodeDecodeString16Test.RoundtripsHelloWorld.
        // additional info=
        VectorWasmType::push_back_move_move_4(expected, /* major type= */ (2 << 5) | 20);
        let mut range = array::<u8, 20> {
            __elems: [b'H', 0, b'e', 0, b'l', 0, b'l', 0, b'o', 0, b',', 0, b' ', 0, 0x3c, 0xd8, 0x0e, 0xdf, b'.', 0],
        };
        for ch in rt::values(array::<u8, 20>::begin(&raw mut range).__i, array::<u8, 20>::end(&raw mut range).__i) {
            VectorWasmType::push_back_3(expected, ch);
        }
        encode_string8(span_from(c"double".as_ptr()), expected);
        encode_double(3.1415, expected);
        encode_string8(span_from(c"int".as_ptr()), expected);
        encode_int32(1, expected);
        encode_string8(span_from(c"negative int".as_ptr()), expected);
        encode_int32(-1, expected);
        encode_string8(span_from(c"bool".as_ptr()), expected);
        VectorWasmType::push_back_move_move_4(expected, (7 << 5) | 21); // RFC 7049 Section 2.3, Table 2: true
        encode_string8(span_from(c"null".as_ptr()), expected);
        VectorWasmType::push_back_move_move_4(expected, (7 << 5) | 22); // RFC 7049 Section 2.3, Table 2: null
        encode_string8(span_from(c"array".as_ptr()), expected);
        VectorWasmType::push_back_move_move_4(expected, 0xd8); // envelope (tag first byte)
        VectorWasmType::push_back_move_move_4(expected, 0x18); // envelope (tag second byte)
        VectorWasmType::push_back_move_move_4(expected, 0x5a); // byte string with 32 bit length
        // the length is 5 bytes (that's up to end indef length array below).
        let mut range_2 = array::<u8, 4> { __elems: [0, 0, 0, 5] };
        for ch in rt::values(array::<u8, 4>::begin(&raw mut range_2).__i, array::<u8, 4>::end(&raw mut range_2).__i) {
            VectorWasmType::push_back_3(expected, ch);
        }
        VectorWasmType::push_back_move_move_4(expected, 0x9f); // RFC 7049 Section 2.2.1, indef length array start
        VectorWasmType::push_back_move_move_4(expected, 1); // Three UNSIGNED values (easy since Major Type 0)
        VectorWasmType::push_back_move_move_4(expected, 2);
        VectorWasmType::push_back_move_move_4(expected, 3);
        VectorWasmType::push_back_move_move_4(expected, 0xff); // End indef length array
        VectorWasmType::push_back_move_move_4(expected, 0xff); // End indef length map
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        767,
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
            {
                rt::temp!(t, ElementsAreArrayMatcher<u8>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<u8>>(t_2.p(), {
                    elements_are_array::<VectorWasmType>(t.p(), expected);
                    t.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::call::<
                    VectorWasmType,
                    ElementsAreArrayMatcher<u8>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_2.live(), c"encoded".as_ptr(), &raw const encoded);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        768,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // And now we roundtrip, decoding the message we just encoded.
        rt::object!(basic_string<i8>, decoded = <basic_string<i8>>::construct());
        rt::scoped!(UniquePtrParserHandler, json_encoder = new_json_encoder_string(decoded, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(&raw mut encoded), json_encoder.get());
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        775,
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
                c"decoded".as_ptr(),
                json,
                decoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        776,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_CBOR_ROUNDTRIP_ENCODING_DECODING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_cbor_roundtrip_encoding_decoding_test_test_info() {
    *JSON_CBOR_ROUNDTRIP_ENCODING_DECODING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonCborRoundtripEncodingDecodingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonCborRoundtrip".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EncodingDecoding".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    711,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                711,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                711,
            ),
            UniquePtrJsonCborRoundtripEncodingDecodingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonCborRoundtripEncodingDecodingTest>>(TestFactoryImplVtable::<JsonCborRoundtripEncodingDecodingTest>::new_json_cbor_roundtrip_encoding_decoding_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonCborRoundtripEncodingDecodingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const JSON_CBOR_ROUNDTRIP_ENCODING_DECODING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: JsonCborRoundtripEncodingDecodingTestVtable {
        destroy: JsonCborRoundtripEncodingDecodingTest::destroy,
        delete: |p0| unsafe {
            JsonCborRoundtripEncodingDecodingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonCborRoundtripEncodingDecodingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonCborRoundtripMoreRoundtripExamplesTest {
    pub base: Test,
}

impl JsonCborRoundtripMoreRoundtripExamplesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Tests that after closing a nested objects, additional key/value pairs
        // are considered.
        rt::local!(examples, VectorStringAllocator);
        {
            rt::temp!(t, [basic_string<i8>; 2]);
            let a = t.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(
                a,
                c"{\"foo\":{\"bar\":1},\"baz\":2}".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::construct_with_s(
                a.add(1),
                c"{\"foo\":[1,2,3],\"baz\":2}".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                examples,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 2 },
            );
        }
        let _examples = rt::guard(examples);
        for json in rt::each(VectorStringAllocator::begin(examples).__i, VectorStringAllocator::end(examples).__i) {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                ScopedTrace::construct_string(
                    gtest_trace,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                    785,
                    {
                        add_move(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"example: ".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            json,
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_trace = rt::guard(gtest_trace);
            rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
            let mut status = Status::new();
            rt::scoped!(UniquePtrParserHandler, encoder = new_cbor_encoder(&raw mut encoded, &raw mut status));
            let ascii_in = span_from_string(json);
            parse_json(ascii_in, encoder.get());
            rt::object!(basic_string<i8>, decoded = <basic_string<i8>>::construct());
            rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(decoded, &raw mut status));
            parse_cbor(span::<u8, *const u8>::from_r_vector_ref(&raw mut encoded), json_writer.get());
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            795,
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
                    c"decoded".as_ptr(),
                    json,
                    decoded,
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            796,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static JSON_CBOR_ROUNDTRIP_MORE_ROUNDTRIP_EXAMPLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_cbor_roundtrip_more_roundtrip_examples_test_test_info() {
    *JSON_CBOR_ROUNDTRIP_MORE_ROUNDTRIP_EXAMPLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonCborRoundtripMoreRoundtripExamplesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonCborRoundtrip".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoreRoundtripExamples".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    779,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                779,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                779,
            ),
            UniquePtrJsonCborRoundtripMoreRoundtripExamplesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonCborRoundtripMoreRoundtripExamplesTest>>(TestFactoryImplVtable::<JsonCborRoundtripMoreRoundtripExamplesTest>::new_json_cbor_roundtrip_more_roundtrip_examples_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonCborRoundtripMoreRoundtripExamplesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const JSON_CBOR_ROUNDTRIP_MORE_ROUNDTRIP_EXAMPLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: JsonCborRoundtripMoreRoundtripExamplesTestVtable {
        destroy: JsonCborRoundtripMoreRoundtripExamplesTest::destroy,
        delete: |p0| unsafe {
            JsonCborRoundtripMoreRoundtripExamplesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonCborRoundtripMoreRoundtripExamplesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest {
    pub base: Test,
}

impl JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The ParserHandler::handle_binary is a special case: The JSON parser
        // will never call this method, because JSON does not natively support the
        // binary type. So, we can't fully roundtrip. However, the other direction
        // works: binary will be rendered in JSON, as a base64 string. So, we make
        // calls to the encoder directly here, to construct a message, and one of
        // these calls is ::handle_binary, to which we pass a "binary" string
        // containing "Hello, world.".
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, encoder = new_cbor_encoder(&raw mut encoded, &raw mut status));
        let object = encoder.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_map_begin)(object);
        // Emit a key.
        rt::object!(
            key = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[b'f' as u16, b'o' as u16, b'o' as u16] as *const [u16; 3] as *const u16,
                __size: 3
            })
        );
        let object_2 = encoder.arrow();
        ((**(object_2 as *const *const ParserHandlerVtable)).handle_string16)(object_2, span_from_vector::<u16>(key));
        // Emit the binary payload, an arbitrary array of bytes that happens to
        // be the ascii message "Hello, world.".
        {
            let mut t = rt::room!([u8; 13]);
            rt::temp!(t_2, VectorWasmType);
            let object_3 = encoder.arrow();
            ((**(object_3 as *const *const ParserHandlerVtable)).handle_binary)(
                object_3,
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
        let object_3 = encoder.arrow();
        ((**(object_3 as *const *const ParserHandlerVtable)).handle_map_end)(object_3);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        820,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Now drive the json writer via the CBOR decoder.
        rt::object!(basic_string<i8>, decoded = <basic_string<i8>>::construct());
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(decoded, &raw mut status));
        parse_cbor(span_from_vector::<u8>(&raw const encoded), json_writer.get());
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        827,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // "Hello, world." in base64 is "SGVsbG8sIHdvcmxkLg==".
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 31], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"{\\\"foo\\\":\\\"SGVsbG8sIHdvcmxkLg==\\\"}\"".as_ptr(),
                c"decoded".as_ptr(),
                rt::literal(b"{\"foo\":\"SGVsbG8sIHdvcmxkLg==\"}\0"),
                decoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        829,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_TO_CBOR_ENCODER_TEST_HELLO_WORLD_BINARY_WITH_TRIP_TO_JSON_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_json_to_cbor_encoder_test_hello_world_binary_with_trip_to_json_test_test_info() {
    *JSON_TO_CBOR_ENCODER_TEST_HELLO_WORLD_BINARY_WITH_TRIP_TO_JSON_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSONToCBOREncoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HelloWorldBinary_WithTripToJson".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    800,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                800,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                800,
            ),
            UniquePtrJSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest>>(TestFactoryImplVtable::<JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest>::new_json_to_cbor_encoder_test_hello_world_binary_with_trip_to_json_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const JSON_TO_CBOR_ENCODER_TEST_HELLO_WORLD_BINARY_WITH_TRIP_TO_JSON_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTestVtable {
        destroy: JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest::destroy,
        delete: |p0| unsafe {
            JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl ParseCBORTestParseEmptyCBORMessageTest {
    pub unsafe fn test_body(this: *mut Self) {
        // An envelope starting with 0xd8, 0x5a, with the byte length
        // of 2, containing a map that's empty (0xbf for map
        // start, and 0xff for map end).
        rt::object!(
            in_ = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 2, 0xbf, 0xff] as *const [u8; 8] as *const u8,
                __size: 8
            })
        );
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(in_), json_writer.get());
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        846,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 3], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"{}\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"{}\0"),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        847,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_PARSE_EMPTY_CBOR_MESSAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_parse_empty_cbor_message_test_test_info() {
    *PARSE_CBOR_TEST_PARSE_EMPTY_CBOR_MESSAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestParseEmptyCBORMessageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParseEmptyCBORMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    836,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                836,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                836,
            ),
            UniquePtrParseCBORTestParseEmptyCBORMessageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestParseEmptyCBORMessageTest>>(TestFactoryImplVtable::<ParseCBORTestParseEmptyCBORMessageTest>::new_parse_cbor_test_parse_empty_cbor_message_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestParseEmptyCBORMessageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const PARSE_CBOR_TEST_PARSE_EMPTY_CBOR_MESSAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // =============================================================================
        // cbor::parse_cbor - for receiving streaming parser events for CBOR messages
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestParseEmptyCBORMessageTestVtable {
        destroy: ParseCBORTestParseEmptyCBORMessageTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestParseEmptyCBORMessageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestParseEmptyCBORMessageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestParseCBORHelloWorldTest {
    pub base: Test,
}

impl ParseCBORTestParseCBORHelloWorldTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 27;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, payload_len] as *const [u8; 6] as *const u8,
                __size: 6
            })
        );
        VectorWasmType::push_back_move_move_4(bytes, 0xbf); // start indef length map.
        encode_string8(span_from(c"msg".as_ptr()), bytes); // key: msg
        // Now write the value, the familiar "Hello, 🌎." where the globe is expressed
        // as two utf16 chars.
        // additional info=
        VectorWasmType::push_back_move_move_4(bytes, /* major type= */ (2 << 5) | 20);
        let mut range = array::<u8, 20> {
            __elems: [b'H', 0, b'e', 0, b'l', 0, b'l', 0, b'o', 0, b',', 0, b' ', 0, 0x3c, 0xd8, 0x0e, 0xdf, b'.', 0],
        };
        for ch in rt::values(array::<u8, 20>::begin(&raw mut range).__i, array::<u8, 20>::end(&raw mut range).__i) {
            VectorWasmType::push_back_3(bytes, ch);
        }
        VectorWasmType::push_back_move_move_4(bytes, 0xff); // stop byte
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(6),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        863,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        870,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 31], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"{\\\"msg\\\":\\\"Hello, \\\\ud83c\\\\udf0e.\\\"}\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"{\"msg\":\"Hello, \\ud83c\\udf0e.\"}\0"),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        871,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_PARSE_CBOR_HELLO_WORLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_parse_cbor_hello_world_test_test_info() {
    *PARSE_CBOR_TEST_PARSE_CBOR_HELLO_WORLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestParseCBORHelloWorldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParseCBORHelloWorld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    850,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                850,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                850,
            ),
            UniquePtrParseCBORTestParseCBORHelloWorldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestParseCBORHelloWorldTest>>(TestFactoryImplVtable::<ParseCBORTestParseCBORHelloWorldTest>::new_parse_cbor_test_parse_cbor_hello_world_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestParseCBORHelloWorldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const PARSE_CBOR_TEST_PARSE_CBOR_HELLO_WORLD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestParseCBORHelloWorldTestVtable {
        destroy: ParseCBORTestParseCBORHelloWorldTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestParseCBORHelloWorldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestParseCBORHelloWorldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestUTF8IsSupportedInKeysTest {
    pub base: Test,
}

impl ParseCBORTestUTF8IsSupportedInKeysTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 11;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, /* envelope */ 0x5a, 0, 0, 0, payload_len] as *const [u8; 6] as *const u8,
                __size: 6
            })
        );
        VectorWasmType::push_back_move_move_4(bytes, encode_indefinite_length_map_start());
        // Two UTF16 chars.
        encode_string8(span_from(c"🌎".as_ptr()), bytes);
        // Can be encoded as a single UTF16 char.
        encode_string8(span_from(c"☾".as_ptr()), bytes);
        VectorWasmType::push_back_move_move_4(bytes, encode_stop());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(6),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        884,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        891,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 26], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"{\\\"\\\\ud83c\\\\udf0e\\\":\\\"\\\\u263e\\\"}\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"{\"\\ud83c\\udf0e\":\"\\u263e\"}\0"),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        892,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_UTF8_IS_SUPPORTED_IN_KEYS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_utf8_is_supported_in_keys_test_test_info() {
    *PARSE_CBOR_TEST_UTF8_IS_SUPPORTED_IN_KEYS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestUTF8IsSupportedInKeysTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UTF8IsSupportedInKeys".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    874,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                874,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                874,
            ),
            UniquePtrParseCBORTestUTF8IsSupportedInKeysTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestUTF8IsSupportedInKeysTest>>(TestFactoryImplVtable::<ParseCBORTestUTF8IsSupportedInKeysTest>::new_parse_cbor_test_utf8_is_supported_in_keys_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestUTF8IsSupportedInKeysTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const PARSE_CBOR_TEST_UTF8_IS_SUPPORTED_IN_KEYS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestUTF8IsSupportedInKeysTestVtable {
        destroy: ParseCBORTestUTF8IsSupportedInKeysTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestUTF8IsSupportedInKeysTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestUTF8IsSupportedInKeysTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestNoInputErrorTest {
    pub base: Test,
}

impl ParseCBORTestNoInputErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, in_ = VectorWasmType::new());
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(&raw mut in_), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 0);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        902,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        903,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_NO_INPUT_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_no_input_error_test_test_info() {
    *PARSE_CBOR_TEST_NO_INPUT_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestNoInputErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    895,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                895,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                895,
            ),
            UniquePtrParseCBORTestNoInputErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestNoInputErrorTest>>(
                    TestFactoryImplVtable::<ParseCBORTestNoInputErrorTest>::new_parse_cbor_test_no_input_error_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestNoInputErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const PARSE_CBOR_TEST_NO_INPUT_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: ParseCBORTestNoInputErrorTestVtable {
            destroy: ParseCBORTestNoInputErrorTest::destroy,
            delete: |p0| unsafe {
                ParseCBORTestNoInputErrorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ParseCBORTestNoInputErrorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestUnexpectedEofExpectedValueErrorTest {
    pub base: Test,
}

impl ParseCBORTestUnexpectedEofExpectedValueErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 5;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf] as *const [u8; 7] as *const u8,
                __size: 7
            })
        ); // map start
        // A key; so value would be next.
        encode_string8(span_from(c"key".as_ptr()), bytes);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(6),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        912,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_UNEXPECTED_EOF_EXPECTED_VALUE, VectorWasmType::size(bytes));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        919,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        920,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_UNEXPECTED_EOF_EXPECTED_VALUE_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_unexpected_eof_expected_value_error_test_test_info() {
    *PARSE_CBOR_TEST_UNEXPECTED_EOF_EXPECTED_VALUE_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestUnexpectedEofExpectedValueErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnexpectedEofExpectedValueError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    906,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                906,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                906,
            ),
            UniquePtrParseCBORTestUnexpectedEofExpectedValueErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestUnexpectedEofExpectedValueErrorTest>>(TestFactoryImplVtable::<ParseCBORTestUnexpectedEofExpectedValueErrorTest>::new_parse_cbor_test_unexpected_eof_expected_value_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestUnexpectedEofExpectedValueErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const PARSE_CBOR_TEST_UNEXPECTED_EOF_EXPECTED_VALUE_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestUnexpectedEofExpectedValueErrorTestVtable {
        destroy: ParseCBORTestUnexpectedEofExpectedValueErrorTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestUnexpectedEofExpectedValueErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestUnexpectedEofExpectedValueErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestUnexpectedEofInArrayErrorTest {
    pub base: Test,
}

impl ParseCBORTestUnexpectedEofInArrayErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 8;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf] as *const [u8; 7] as *const u8,
                __size: 7
            })
        ); // The byte for starting a map.
        // A key; so value would be next.
        encode_string8(span_from(c"array".as_ptr()), bytes);
        VectorWasmType::push_back_move_move_4(bytes, 0x9f); // byte for indefinite length array start.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(6),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        930,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_UNEXPECTED_EOF_IN_ARRAY, VectorWasmType::size(bytes));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        937,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        938,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_ARRAY_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_unexpected_eof_in_array_error_test_test_info() {
    *PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_ARRAY_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestUnexpectedEofInArrayErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnexpectedEofInArrayError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    923,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                923,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                923,
            ),
            UniquePtrParseCBORTestUnexpectedEofInArrayErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestUnexpectedEofInArrayErrorTest>>(TestFactoryImplVtable::<ParseCBORTestUnexpectedEofInArrayErrorTest>::new_parse_cbor_test_unexpected_eof_in_array_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestUnexpectedEofInArrayErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_ARRAY_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestUnexpectedEofInArrayErrorTestVtable {
        destroy: ParseCBORTestUnexpectedEofInArrayErrorTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestUnexpectedEofInArrayErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestUnexpectedEofInArrayErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestUnexpectedEofInMapErrorTest {
    pub base: Test,
}

impl ParseCBORTestUnexpectedEofInMapErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 1;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf] as *const [u8; 7] as *const u8,
                __size: 7
            })
        ); // The byte for starting a map.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(6),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        945,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_UNEXPECTED_EOF_IN_MAP, 7);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        951,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        952,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_MAP_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_unexpected_eof_in_map_error_test_test_info() {
    *PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_MAP_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestUnexpectedEofInMapErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnexpectedEofInMapError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    941,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                941,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                941,
            ),
            UniquePtrParseCBORTestUnexpectedEofInMapErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestUnexpectedEofInMapErrorTest>>(TestFactoryImplVtable::<ParseCBORTestUnexpectedEofInMapErrorTest>::new_parse_cbor_test_unexpected_eof_in_map_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestUnexpectedEofInMapErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_MAP_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestUnexpectedEofInMapErrorTestVtable {
        destroy: ParseCBORTestUnexpectedEofInMapErrorTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestUnexpectedEofInMapErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestUnexpectedEofInMapErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestEnvelopeEncodingLegacyTest {
    pub base: Test,
}

impl ParseCBORTestEnvelopeEncodingLegacyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 8;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, payload_len] as *const [u8; 6] as *const u8,
                __size: 6
            })
        ); // envelope
        VectorWasmType::push_back_move_move_4(bytes, encode_indefinite_length_map_start());
        encode_string8(span_from(c"foo".as_ptr()), bytes);
        encode_int32(42, bytes);
        VectorWasmType::emplace_back_6(bytes, encode_stop());
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        967,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<basic_string<i8>, [i8; 11]>(
                &raw mut gtest_ar,
                c"out".as_ptr(),
                c"\"{\\\"foo\\\":42}\"".as_ptr(),
                out,
                rt::literal(b"{\"foo\":42}\0"),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        968,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_ENVELOPE_ENCODING_LEGACY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_envelope_encoding_legacy_test_test_info() {
    *PARSE_CBOR_TEST_ENVELOPE_ENCODING_LEGACY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestEnvelopeEncodingLegacyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EnvelopeEncodingLegacy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    955,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                955,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                955,
            ),
            UniquePtrParseCBORTestEnvelopeEncodingLegacyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestEnvelopeEncodingLegacyTest>>(TestFactoryImplVtable::<ParseCBORTestEnvelopeEncodingLegacyTest>::new_parse_cbor_test_envelope_encoding_legacy_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestEnvelopeEncodingLegacyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const PARSE_CBOR_TEST_ENVELOPE_ENCODING_LEGACY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestEnvelopeEncodingLegacyTestVtable {
        destroy: ParseCBORTestEnvelopeEncodingLegacyTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestEnvelopeEncodingLegacyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestEnvelopeEncodingLegacyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestEnvelopeEncodingBySpecTest {
    pub base: Test,
}

impl ParseCBORTestEnvelopeEncodingBySpecTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 8;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x18, 0x5a, 0, 0, 0, payload_len] as *const [u8; 7] as *const u8,
                __size: 7
            })
        ); // envelope
        VectorWasmType::push_back_move_move_4(bytes, encode_indefinite_length_map_start());
        encode_string8(span_from(c"foo".as_ptr()), bytes);
        encode_int32(42, bytes);
        VectorWasmType::emplace_back_6(bytes, encode_stop());
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        984,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<basic_string<i8>, [i8; 11]>(
                &raw mut gtest_ar,
                c"out".as_ptr(),
                c"\"{\\\"foo\\\":42}\"".as_ptr(),
                out,
                rt::literal(b"{\"foo\":42}\0"),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        985,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_ENVELOPE_ENCODING_BY_SPEC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_envelope_encoding_by_spec_test_test_info() {
    *PARSE_CBOR_TEST_ENVELOPE_ENCODING_BY_SPEC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestEnvelopeEncodingBySpecTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EnvelopeEncodingBySpec".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    971,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                971,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                971,
            ),
            UniquePtrParseCBORTestEnvelopeEncodingBySpecTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestEnvelopeEncodingBySpecTest>>(TestFactoryImplVtable::<ParseCBORTestEnvelopeEncodingBySpecTest>::new_parse_cbor_test_envelope_encoding_by_spec_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestEnvelopeEncodingBySpecTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const PARSE_CBOR_TEST_ENVELOPE_ENCODING_BY_SPEC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestEnvelopeEncodingBySpecTestVtable {
        destroy: ParseCBORTestEnvelopeEncodingBySpecTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestEnvelopeEncodingBySpecTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestEnvelopeEncodingBySpecTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestNoEmptyEnvelopesAllowedTest {
    pub base: Test,
}

impl ParseCBORTestNoEmptyEnvelopesAllowedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 0] as *const [u8; 6] as *const u8,
                __size: 6
            })
        ); // envelope
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE, VectorWasmType::size(bytes));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        996,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        997,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_NO_EMPTY_ENVELOPES_ALLOWED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_no_empty_envelopes_allowed_test_test_info() {
    *PARSE_CBOR_TEST_NO_EMPTY_ENVELOPES_ALLOWED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestNoEmptyEnvelopesAllowedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoEmptyEnvelopesAllowed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    988,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                988,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                988,
            ),
            UniquePtrParseCBORTestNoEmptyEnvelopesAllowedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestNoEmptyEnvelopesAllowedTest>>(TestFactoryImplVtable::<ParseCBORTestNoEmptyEnvelopesAllowedTest>::new_parse_cbor_test_no_empty_envelopes_allowed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestNoEmptyEnvelopesAllowedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const PARSE_CBOR_TEST_NO_EMPTY_ENVELOPES_ALLOWED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestNoEmptyEnvelopesAllowedTestVtable {
        destroy: ParseCBORTestNoEmptyEnvelopesAllowedTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestNoEmptyEnvelopesAllowedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestNoEmptyEnvelopesAllowedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest {
    pub base: Test,
}

impl ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The top level is a map with key "foo", and the value
        // is an envelope that contains just a number (1). We don't
        // allow numbers to be contained in an envelope though, only
        // maps and arrays.
        let payload_len: u8 = 8;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, /* envelope */ payload_len, encode_indefinite_length_map_start()]
                    as *const [u8; 7] as *const u8,
                __size: 7
            })
        );
        encode_string8(span_from(c"foo".as_ptr()), bytes);
        // payload_len
        {
            rt::local!(t, [i32; 6]);
            *(t as *mut i32) = 0xd8;
            *(t as *mut i32).add(1) = 0x5a;
            *(t as *mut i32).add(2) = 0;
            *(t as *mut i32).add(3) = 0;
            *(t as *mut i32).add(4) = 0;
            *(t as *mut i32).add(5) = 1;
            let range = initializer_list::<i32> { __begin: t as *const i32, __size: 6 };
            for at_1 in rt::each(range.begin(), range.end()) {
                let byte = *at_1 as u8;
                VectorWasmType::emplace_back_6(bytes, byte);
            }
        }
        let error_pos = VectorWasmType::size(bytes);
        VectorWasmType::push_back_move_move_4(bytes, 1); // Envelope contents / payload = number 1.
        VectorWasmType::emplace_back_6(bytes, encode_stop());
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE, error_pos);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1026,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1027,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_ONLY_MAPS_AND_ARRAYS_SUPPORTED_INSIDE_ENVELOPES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_only_maps_and_arrays_supported_inside_envelopes_test_test_info() {
    *PARSE_CBOR_TEST_ONLY_MAPS_AND_ARRAYS_SUPPORTED_INSIDE_ENVELOPES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OnlyMapsAndArraysSupportedInsideEnvelopes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1000,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1000,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1000,
            ),
            UniquePtrParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest>,
                >(TestFactoryImplVtable::<
                    ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest,
                >::new_parse_cbor_test_only_maps_and_arrays_supported_inside_envelopes_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const PARSE_CBOR_TEST_ONLY_MAPS_AND_ARRAYS_SUPPORTED_INSIDE_ENVELOPES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTestVtable {
        destroy: ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestInvalidMapKeyErrorTest {
    pub base: Test,
}

impl ParseCBORTestInvalidMapKeyErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 2;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    0xd8u8,
                    0x5a,
                    0,
                    0,
                    0,
                    /* envelope */ payload_len,
                    /* map start */ 0xbf,
                    (7 << 5) | 22
                ] as *const [u8; 8] as *const u8,
                __size: 8
            })
        ); // null (not a valid map key)
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(6),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1036,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_INVALID_MAP_KEY, 7);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1042,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1043,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_INVALID_MAP_KEY_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_invalid_map_key_error_test_test_info() {
    *PARSE_CBOR_TEST_INVALID_MAP_KEY_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestInvalidMapKeyErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidMapKeyError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1030,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1030,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1030,
            ),
            UniquePtrParseCBORTestInvalidMapKeyErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestInvalidMapKeyErrorTest>>(TestFactoryImplVtable::<ParseCBORTestInvalidMapKeyErrorTest>::new_parse_cbor_test_invalid_map_key_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestInvalidMapKeyErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const PARSE_CBOR_TEST_INVALID_MAP_KEY_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestInvalidMapKeyErrorTestVtable {
        destroy: ParseCBORTestInvalidMapKeyErrorTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestInvalidMapKeyErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestInvalidMapKeyErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn make_nested_cbor(ret: *mut VectorWasmType, depth: i32) {
    *ret = VectorWasmType::new();
    let _bytes = rt::guard(ret);
    rt::scoped!(VectorEnvelopeEncoder, envelopes = VectorEnvelopeEncoder::new());
    for _ in 0..depth {
        VectorEnvelopeEncoder::emplace_back_3(&raw mut envelopes);
        EnvelopeEncoder::encode_start(VectorEnvelopeEncoder::back(&raw mut envelopes), ret);
        VectorWasmType::push_back_move_move_4(ret, 0xbf); // indef length map start
        encode_string8(span_from(c"key".as_ptr()), ret);
    }
    encode_string8(span_from(c"innermost_value".as_ptr()), ret);
    for _ in 0..depth {
        VectorWasmType::push_back_move_move_4(ret, 0xff); // stop byte, finishes map.
        EnvelopeEncoder::encode_stop(VectorEnvelopeEncoder::back(&raw mut envelopes), ret);
        VectorEnvelopeEncoder::pop_back(&raw mut envelopes);
    }
    core::mem::forget(_bytes);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestStackLimitExceededErrorTest {
    pub base: Test,
}

impl ParseCBORTestStackLimitExceededErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // Depth 3: no stack limit exceeded error and is easy to inspect.
            rt::object!(VectorWasmType, bytes = make_nested_cbor(3));
            rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
            let mut status = Status::new();
            rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
            parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1072,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<[i8; 42], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"{\\\"key\\\":{\\\"key\\\":{\\\"key\\\":\\\"innermost_value\\\"}}}\"".as_ptr(),
                    c"out".as_ptr(),
                    rt::literal(b"{\"key\":{\"key\":{\"key\":\"innermost_value\"}}}\0"),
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1073,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            // Depth 300: no stack limit exceeded.
            rt::object!(VectorWasmType, bytes = make_nested_cbor(300));
            rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
            let mut status = Status::new();
            rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
            parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1082,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // We just want to know the length of one opening map so we can compute
        // where the error is encountered. So we look at a small example and find
        // the second envelope start.
        rt::object!(VectorWasmType, small_example = make_nested_cbor(3));
        let mut opening_segment_size: usize = 1; // Start after the first envelope start.
        while opening_segment_size < VectorWasmType::size(small_example)
            && *VectorWasmType::index(small_example, opening_segment_size) != 0xd8
        {
            opening_segment_size += 1;
        }
        {
            // Depth 301: limit exceeded.
            rt::object!(VectorWasmType, bytes = make_nested_cbor(301));
            rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
            let mut status = Status::new();
            rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
            parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is(t.p(), Error::CBOR_STACK_LIMIT_EXCEEDED, opening_segment_size.wrapping_mul(301));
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1102,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            // Depth 320: still limit exceeded, and at the same pos as for 1001
            rt::object!(VectorWasmType, bytes = make_nested_cbor(320));
            rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
            let mut status = Status::new();
            rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
            parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is(t.p(), Error::CBOR_STACK_LIMIT_EXCEEDED, opening_segment_size.wrapping_mul(301));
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1112,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_STACK_LIMIT_EXCEEDED_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_stack_limit_exceeded_error_test_test_info() {
    *PARSE_CBOR_TEST_STACK_LIMIT_EXCEEDED_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestStackLimitExceededErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackLimitExceededError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1064,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1064,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1064,
            ),
            UniquePtrParseCBORTestStackLimitExceededErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestStackLimitExceededErrorTest>>(TestFactoryImplVtable::<ParseCBORTestStackLimitExceededErrorTest>::new_parse_cbor_test_stack_limit_exceeded_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestStackLimitExceededErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const PARSE_CBOR_TEST_STACK_LIMIT_EXCEEDED_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestStackLimitExceededErrorTestVtable {
        destroy: ParseCBORTestStackLimitExceededErrorTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestStackLimitExceededErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestStackLimitExceededErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestUnsupportedValueErrorTest {
    pub base: Test,
}

impl ParseCBORTestUnsupportedValueErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 6;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf] as *const [u8; 7] as *const u8,
                __size: 7
            })
        ); // map start
        encode_string8(span_from(c"key".as_ptr()), bytes);
        let error_pos = VectorWasmType::size(bytes);
        VectorWasmType::push_back_move_move_4(bytes, (6 << 5) | 5); // tags aren't supported yet.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(6),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_UNSUPPORTED_VALUE, error_pos);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1130,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_UNSUPPORTED_VALUE_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_unsupported_value_error_test_test_info() {
    *PARSE_CBOR_TEST_UNSUPPORTED_VALUE_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestUnsupportedValueErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnsupportedValueError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1116,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1116,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1116,
            ),
            UniquePtrParseCBORTestUnsupportedValueErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestUnsupportedValueErrorTest>>(TestFactoryImplVtable::<ParseCBORTestUnsupportedValueErrorTest>::new_parse_cbor_test_unsupported_value_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestUnsupportedValueErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const PARSE_CBOR_TEST_UNSUPPORTED_VALUE_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestUnsupportedValueErrorTestVtable {
        destroy: ParseCBORTestUnsupportedValueErrorTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestUnsupportedValueErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestUnsupportedValueErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestInvalidString16ErrorTest {
    pub base: Test,
}

impl ParseCBORTestInvalidString16ErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 11;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf] as *const [u8; 7] as *const u8,
                __size: 7
            })
        ); // map start
        encode_string8(span_from(c"key".as_ptr()), bytes);
        let error_pos = VectorWasmType::size(bytes);
        // a BYTE_STRING of length 5 as value; since we interpret these as string16,
        // it's going to be invalid as each character would need two bytes, but
        // 5 isn't divisible by 2.
        VectorWasmType::push_back_move_move_4(bytes, (2 << 5) | 5);
        for _ in 0..5i32 {
            VectorWasmType::push_back_move_move_4(bytes, b' ');
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(6),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_INVALID_STRING16, error_pos);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1152,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_INVALID_STRING16_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_invalid_string16_error_test_test_info() {
    *PARSE_CBOR_TEST_INVALID_STRING16_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestInvalidString16ErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidString16Error".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1134,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1134,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1134,
            ),
            UniquePtrParseCBORTestInvalidString16ErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestInvalidString16ErrorTest>>(TestFactoryImplVtable::<ParseCBORTestInvalidString16ErrorTest>::new_parse_cbor_test_invalid_string16_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestInvalidString16ErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const PARSE_CBOR_TEST_INVALID_STRING16_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestInvalidString16ErrorTestVtable {
        destroy: ParseCBORTestInvalidString16ErrorTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestInvalidString16ErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestInvalidString16ErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestInvalidString8ErrorTest {
    pub base: Test,
}

impl ParseCBORTestInvalidString8ErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 6;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf] as *const [u8; 7] as *const u8,
                __size: 7
            })
        ); // map start
        encode_string8(span_from(c"key".as_ptr()), bytes);
        let error_pos = VectorWasmType::size(bytes);
        // a STRING of length 5 as value, but we're at the end of the bytes array
        // so it can't be decoded successfully.
        VectorWasmType::push_back_move_move_4(bytes, (3 << 5) | 5);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(6),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_INVALID_STRING8, error_pos);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1171,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_INVALID_STRING8_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_invalid_string8_error_test_test_info() {
    *PARSE_CBOR_TEST_INVALID_STRING8_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestInvalidString8ErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidString8Error".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1156,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1156,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1156,
            ),
            UniquePtrParseCBORTestInvalidString8ErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestInvalidString8ErrorTest>>(TestFactoryImplVtable::<ParseCBORTestInvalidString8ErrorTest>::new_parse_cbor_test_invalid_string8_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestInvalidString8ErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const PARSE_CBOR_TEST_INVALID_STRING8_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestInvalidString8ErrorTestVtable {
        destroy: ParseCBORTestInvalidString8ErrorTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestInvalidString8ErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestInvalidString8ErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestInvalidBinaryErrorTest {
    pub base: Test,
}

impl ParseCBORTestInvalidBinaryErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 9;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf] as *const [u8; 7] as *const u8,
                __size: 7
            })
        ); // map start
        encode_string8(span_from(c"key".as_ptr()), bytes);
        let error_pos = VectorWasmType::size(bytes);
        VectorWasmType::push_back_move_move_4(bytes, (6 << 5) | 22); // base64 hint for JSON; indicates binary
        VectorWasmType::push_back_move_move_4(bytes, (2 << 5) | 10); // BYTE_STRING (major type 2) of length 10
        // Just two garbage bytes, not enough for the binary.
        VectorWasmType::push_back_move_move_4(bytes, 0x31);
        VectorWasmType::push_back_move_move_4(bytes, 0x23);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(6),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_INVALID_BINARY, error_pos);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1192,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_INVALID_BINARY_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_invalid_binary_error_test_test_info() {
    *PARSE_CBOR_TEST_INVALID_BINARY_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestInvalidBinaryErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidBinaryError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1175,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1175,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1175,
            ),
            UniquePtrParseCBORTestInvalidBinaryErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestInvalidBinaryErrorTest>>(TestFactoryImplVtable::<ParseCBORTestInvalidBinaryErrorTest>::new_parse_cbor_test_invalid_binary_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestInvalidBinaryErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const PARSE_CBOR_TEST_INVALID_BINARY_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestInvalidBinaryErrorTestVtable {
        destroy: ParseCBORTestInvalidBinaryErrorTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestInvalidBinaryErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestInvalidBinaryErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestInvalidDoubleErrorTest {
    pub base: Test,
}

impl ParseCBORTestInvalidDoubleErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 8;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf] as *const [u8; 7] as *const u8,
                __size: 7
            })
        ); // map start
        encode_string8(span_from(c"key".as_ptr()), bytes);
        let error_pos = VectorWasmType::size(bytes);
        VectorWasmType::push_back_move_move_4(bytes, (7 << 5) | 27); // initial byte for double
        // Just two garbage bytes, not enough to represent an actual double.
        VectorWasmType::push_back_move_move_4(bytes, 0x31);
        VectorWasmType::push_back_move_move_4(bytes, 0x23);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(6),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_INVALID_DOUBLE, error_pos);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1212,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_INVALID_DOUBLE_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_invalid_double_error_test_test_info() {
    *PARSE_CBOR_TEST_INVALID_DOUBLE_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestInvalidDoubleErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidDoubleError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1196,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1196,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1196,
            ),
            UniquePtrParseCBORTestInvalidDoubleErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestInvalidDoubleErrorTest>>(TestFactoryImplVtable::<ParseCBORTestInvalidDoubleErrorTest>::new_parse_cbor_test_invalid_double_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestInvalidDoubleErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const PARSE_CBOR_TEST_INVALID_DOUBLE_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestInvalidDoubleErrorTestVtable {
        destroy: ParseCBORTestInvalidDoubleErrorTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestInvalidDoubleErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestInvalidDoubleErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestInvalidSignedErrorTest {
    pub base: Test,
}

impl ParseCBORTestInvalidSignedErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 14;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf] as *const [u8; 7] as *const u8,
                __size: 7
            })
        ); // map start
        encode_string8(span_from(c"key".as_ptr()), bytes);
        let error_pos = VectorWasmType::size(bytes);
        // uint64_t max is a perfectly fine value to encode as CBOR unsigned,
        // but we don't support this since we only cover the int32_t range.
        write_token_start(MajorType::UNSIGNED, usize::MAX, bytes);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(6),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_INVALID_INT32, error_pos);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1232,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_INVALID_SIGNED_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_invalid_signed_error_test_test_info() {
    *PARSE_CBOR_TEST_INVALID_SIGNED_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestInvalidSignedErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidSignedError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1216,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1216,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1216,
            ),
            UniquePtrParseCBORTestInvalidSignedErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestInvalidSignedErrorTest>>(TestFactoryImplVtable::<ParseCBORTestInvalidSignedErrorTest>::new_parse_cbor_test_invalid_signed_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestInvalidSignedErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const PARSE_CBOR_TEST_INVALID_SIGNED_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestInvalidSignedErrorTestVtable {
        destroy: ParseCBORTestInvalidSignedErrorTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestInvalidSignedErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestInvalidSignedErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestTrailingJunkTest {
    pub base: Test,
}

impl ParseCBORTestTrailingJunkTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 12;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf] as *const [u8; 7] as *const u8,
                __size: 7
            })
        ); // map start
        encode_string8(span_from(c"key".as_ptr()), bytes);
        encode_string8(span_from(c"value".as_ptr()), bytes);
        VectorWasmType::push_back_move_move_4(bytes, 0xff); // Up to here, it's a perfectly fine msg.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(6),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let error_pos = VectorWasmType::size(bytes);
        // Now write some trailing junk after the message.
        encode_string8(span_from(c"trailing junk".as_ptr()), bytes);
        write_token_start(MajorType::UNSIGNED, usize::MAX, bytes);
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_TRAILING_JUNK, error_pos);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1254,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_TRAILING_JUNK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_trailing_junk_test_test_info() {
    *PARSE_CBOR_TEST_TRAILING_JUNK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestTrailingJunkTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TrailingJunk".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1236,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1236,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1236,
            ),
            UniquePtrParseCBORTestTrailingJunkTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestTrailingJunkTest>>(
                    TestFactoryImplVtable::<ParseCBORTestTrailingJunkTest>::new_parse_cbor_test_trailing_junk_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestTrailingJunkTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const PARSE_CBOR_TEST_TRAILING_JUNK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: ParseCBORTestTrailingJunkTestVtable {
            destroy: ParseCBORTestTrailingJunkTest::destroy,
            delete: |p0| unsafe {
                ParseCBORTestTrailingJunkTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ParseCBORTestTrailingJunkTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestEnvelopeContentsLengthMismatchTest {
    pub base: Test,
}

impl ParseCBORTestEnvelopeContentsLengthMismatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let partial_payload_len: u8 = 5;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, /* envelope */ partial_payload_len, 0xbf] as *const [u8; 7]
                    as *const u8,
                __size: 7
            })
        ); // map start
        encode_string8(span_from(c"key".as_ptr()), bytes);
        // kPartialPayloadLen would need to indicate the length of the entire map,
        // all the way past the 0xff map stop character. Instead, it only covers
        // a portion of the map.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u8>(
                &raw mut gtest_ar,
                c"bytes.size() - 6".as_ptr(),
                c"kPartialPayloadLen".as_ptr(),
                &VectorWasmType::size(bytes).wrapping_sub(6),
                &raw const partial_payload_len,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        encode_string8(span_from(c"value".as_ptr()), bytes);
        VectorWasmType::push_back_move_move_4(bytes, 0xff); // map stop
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span::<u8, *const u8>::from_r_vector_ref(bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, VectorWasmType::size(bytes));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1277,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PARSE_CBOR_TEST_ENVELOPE_CONTENTS_LENGTH_MISMATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_envelope_contents_length_mismatch_test_test_info() {
    *PARSE_CBOR_TEST_ENVELOPE_CONTENTS_LENGTH_MISMATCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseCBORTestEnvelopeContentsLengthMismatchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EnvelopeContentsLengthMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1258,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1258,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1258,
            ),
            UniquePtrParseCBORTestEnvelopeContentsLengthMismatchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseCBORTestEnvelopeContentsLengthMismatchTest>>(TestFactoryImplVtable::<ParseCBORTestEnvelopeContentsLengthMismatchTest>::new_parse_cbor_test_envelope_contents_length_mismatch_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTestEnvelopeContentsLengthMismatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const PARSE_CBOR_TEST_ENVELOPE_CONTENTS_LENGTH_MISMATCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ParseCBORTestEnvelopeContentsLengthMismatchTestVtable {
        destroy: ParseCBORTestEnvelopeContentsLengthMismatchTest::destroy,
        delete: |p0| unsafe {
            ParseCBORTestEnvelopeContentsLengthMismatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseCBORTestEnvelopeContentsLengthMismatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTestEnvelopeStartLegacyTest {
    pub base: Test,
}

impl EnvelopeHeaderTestEnvelopeStartLegacyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    /* Tag start */ 0xd8u8, /* Byte string, 4 bytes length */ 0x5a, 0, 0, 0,
                    /* Length */ 2, 0xbf, 0xff
                ] as *const [u8; 8] as *const u8,
                __size: 8
            })
        ); // map start / map end
        let mut result = EnvelopeHeader::parse(span_from_vector::<u8>(bytes));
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
                    c"result.status()".as_ptr(),
                    StatusOr::<EnvelopeHeader>::status(&raw const result),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1296,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<EqMatcher<u32>>::call::<usize, EqMatcher<u32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<EqMatcher<u32>>(eq::<u32>(6)),
                c"(*result).header_size()".as_ptr(),
                &(*StatusOr::<EnvelopeHeader>::deref(&raw mut result)).header_size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1297,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<EqMatcher<u32>>::call::<usize, EqMatcher<u32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<EqMatcher<u32>>(eq::<u32>(2)),
                c"(*result).content_size()".as_ptr(),
                &(*StatusOr::<EnvelopeHeader>::deref(&raw mut result)).content_size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1298,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<EqMatcher<u32>>::call::<usize, EqMatcher<u32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<EqMatcher<u32>>(eq::<u32>(8)),
                c"(*result).outer_size()".as_ptr(),
                &(*StatusOr::<EnvelopeHeader>::deref(&raw mut result)).outer_size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1299,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENVELOPE_HEADER_TEST_ENVELOPE_START_LEGACY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_envelope_header_test_envelope_start_legacy_test_test_info() {
    *ENVELOPE_HEADER_TEST_ENVELOPE_START_LEGACY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEnvelopeHeaderTestEnvelopeStartLegacyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EnvelopeHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EnvelopeStartLegacy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1290,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1290,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1290,
            ),
            UniquePtrEnvelopeHeaderTestEnvelopeStartLegacyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EnvelopeHeaderTestEnvelopeStartLegacyTest>>(TestFactoryImplVtable::<EnvelopeHeaderTestEnvelopeStartLegacyTest>::new_envelope_header_test_envelope_start_legacy_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EnvelopeHeaderTestEnvelopeStartLegacyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENVELOPE_HEADER_TEST_ENVELOPE_START_LEGACY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EnvelopeHeaderTestEnvelopeStartLegacyTestVtable {
        destroy: EnvelopeHeaderTestEnvelopeStartLegacyTest::destroy,
        delete: |p0| unsafe {
            EnvelopeHeaderTestEnvelopeStartLegacyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EnvelopeHeaderTestEnvelopeStartLegacyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTestEnvelopeStartSpecCompliantTest {
    pub base: Test,
}

impl EnvelopeHeaderTestEnvelopeStartSpecCompliantTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    /* Tag start */ 0xd8u8, /* Tag type (CBOR) */ 0x18,
                    /* Byte string, 4 bytes length */ 0x5a, 0, 0, 0, /* Length */ 2, 0xbf, 0xff
                ] as *const [u8; 9] as *const u8,
                __size: 9
            })
        ); // map start / map end
        let mut result = EnvelopeHeader::parse(span_from_vector::<u8>(bytes));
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
                    c"result.status()".as_ptr(),
                    StatusOr::<EnvelopeHeader>::status(&raw const result),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1309,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<EqMatcher<u32>>::call::<usize, EqMatcher<u32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<EqMatcher<u32>>(eq::<u32>(7)),
                c"(*result).header_size()".as_ptr(),
                &(*StatusOr::<EnvelopeHeader>::deref(&raw mut result)).header_size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1310,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<EqMatcher<u32>>::call::<usize, EqMatcher<u32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<EqMatcher<u32>>(eq::<u32>(2)),
                c"(*result).content_size()".as_ptr(),
                &(*StatusOr::<EnvelopeHeader>::deref(&raw mut result)).content_size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<EqMatcher<u32>>::call::<usize, EqMatcher<u32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<EqMatcher<u32>>(eq::<u32>(9)),
                c"(*result).outer_size()".as_ptr(),
                &(*StatusOr::<EnvelopeHeader>::deref(&raw mut result)).outer_size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1312,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENVELOPE_HEADER_TEST_ENVELOPE_START_SPEC_COMPLIANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_envelope_header_test_envelope_start_spec_compliant_test_test_info() {
    *ENVELOPE_HEADER_TEST_ENVELOPE_START_SPEC_COMPLIANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEnvelopeHeaderTestEnvelopeStartSpecCompliantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EnvelopeHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EnvelopeStartSpecCompliant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1302,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1302,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1302,
            ),
            UniquePtrEnvelopeHeaderTestEnvelopeStartSpecCompliantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EnvelopeHeaderTestEnvelopeStartSpecCompliantTest>>(TestFactoryImplVtable::<EnvelopeHeaderTestEnvelopeStartSpecCompliantTest>::new_envelope_header_test_envelope_start_spec_compliant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EnvelopeHeaderTestEnvelopeStartSpecCompliantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENVELOPE_HEADER_TEST_ENVELOPE_START_SPEC_COMPLIANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EnvelopeHeaderTestEnvelopeStartSpecCompliantTestVtable {
        destroy: EnvelopeHeaderTestEnvelopeStartSpecCompliantTest::destroy,
        delete: |p0| unsafe {
            EnvelopeHeaderTestEnvelopeStartSpecCompliantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EnvelopeHeaderTestEnvelopeStartSpecCompliantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTestEnvelopeStartShortLenTest {
    pub base: Test,
}

impl EnvelopeHeaderTestEnvelopeStartShortLenTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    /* Tag start */ 0xd8u8, /* Tag type (CBOR) */ 0x18,
                    /* Byte string, 1 byte length */ 0x58, /* Length */ 2, 0xbf, 0xff
                ] as *const [u8; 6] as *const u8,
                __size: 6
            })
        ); // map start / map end
        let mut result = EnvelopeHeader::parse(span_from_vector::<u8>(bytes));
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
                    c"result.status()".as_ptr(),
                    StatusOr::<EnvelopeHeader>::status(&raw const result),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<EqMatcher<u32>>::call::<usize, EqMatcher<u32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<EqMatcher<u32>>(eq::<u32>(4)),
                c"(*result).header_size()".as_ptr(),
                &(*StatusOr::<EnvelopeHeader>::deref(&raw mut result)).header_size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<EqMatcher<u32>>::call::<usize, EqMatcher<u32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<EqMatcher<u32>>(eq::<u32>(2)),
                c"(*result).content_size()".as_ptr(),
                &(*StatusOr::<EnvelopeHeader>::deref(&raw mut result)).content_size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1324,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<EqMatcher<u32>>::call::<usize, EqMatcher<u32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<EqMatcher<u32>>(eq::<u32>(6)),
                c"(*result).outer_size()".as_ptr(),
                &(*StatusOr::<EnvelopeHeader>::deref(&raw mut result)).outer_size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ENVELOPE_HEADER_TEST_ENVELOPE_START_SHORT_LEN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_envelope_header_test_envelope_start_short_len_test_test_info() {
    *ENVELOPE_HEADER_TEST_ENVELOPE_START_SHORT_LEN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEnvelopeHeaderTestEnvelopeStartShortLenTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EnvelopeHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EnvelopeStartShortLen".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1315,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1315,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1315,
            ),
            UniquePtrEnvelopeHeaderTestEnvelopeStartShortLenTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EnvelopeHeaderTestEnvelopeStartShortLenTest>>(TestFactoryImplVtable::<EnvelopeHeaderTestEnvelopeStartShortLenTest>::new_envelope_header_test_envelope_start_short_len_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EnvelopeHeaderTestEnvelopeStartShortLenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ENVELOPE_HEADER_TEST_ENVELOPE_START_SHORT_LEN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EnvelopeHeaderTestEnvelopeStartShortLenTestVtable {
        destroy: EnvelopeHeaderTestEnvelopeStartShortLenTest::destroy,
        delete: |p0| unsafe {
            EnvelopeHeaderTestEnvelopeStartShortLenTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EnvelopeHeaderTestEnvelopeStartShortLenTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTestParseFragmentTest {
    pub base: Test,
}

impl EnvelopeHeaderTestParseFragmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    /* Tag start */ 0xd8u8, /* Tag type (CBOR) */ 0x18,
                    /* Byte string, 4 bytes length */ 0x5a, 0, 0, 0, 20, 0xbf
                ] as *const [u8; 8] as *const u8,
                __size: 8
            })
        ); // map start
        let mut result = EnvelopeHeader::parse_from_fragment(span_from_vector::<u8>(bytes));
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
                    c"result.status()".as_ptr(),
                    StatusOr::<EnvelopeHeader>::status(&raw const result),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<EqMatcher<u32>>::call::<usize, EqMatcher<u32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<EqMatcher<u32>>(eq::<u32>(7)),
                c"(*result).header_size()".as_ptr(),
                &(*StatusOr::<EnvelopeHeader>::deref(&raw mut result)).header_size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<EqMatcher<u32>>::call::<usize, EqMatcher<u32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<EqMatcher<u32>>(eq::<u32>(20)),
                c"(*result).content_size()".as_ptr(),
                &(*StatusOr::<EnvelopeHeader>::deref(&raw mut result)).content_size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<EqMatcher<u32>>::call::<usize, EqMatcher<u32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<EqMatcher<u32>>(eq::<u32>(27)),
                c"(*result).outer_size()".as_ptr(),
                &(*StatusOr::<EnvelopeHeader>::deref(&raw mut result)).outer_size(),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        result = EnvelopeHeader::parse(span_from_vector::<u8>(bytes));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, 8);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.status()".as_ptr(),
                    StatusOr::<EnvelopeHeader>::status(&raw const result),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1341,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static ENVELOPE_HEADER_TEST_PARSE_FRAGMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_envelope_header_test_parse_fragment_test_test_info() {
    *ENVELOPE_HEADER_TEST_PARSE_FRAGMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEnvelopeHeaderTestParseFragmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EnvelopeHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParseFragment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1328,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1328,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1328,
            ),
            UniquePtrEnvelopeHeaderTestParseFragmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EnvelopeHeaderTestParseFragmentTest>>(TestFactoryImplVtable::<EnvelopeHeaderTestParseFragmentTest>::new_envelope_header_test_parse_fragment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EnvelopeHeaderTestParseFragmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ENVELOPE_HEADER_TEST_PARSE_FRAGMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: EnvelopeHeaderTestParseFragmentTestVtable {
        destroy: EnvelopeHeaderTestParseFragmentTest::destroy,
        delete: |p0| unsafe {
            EnvelopeHeaderTestParseFragmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EnvelopeHeaderTestParseFragmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// =============================================================================
// cbor::AppendString8EntryToMap - for limited in-place editing of messages
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest<T> {
    pub base: Test,
    pub _of: std::marker::PhantomData<T>,
}

impl AppendString8EntryToMapTest<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const APPEND_STRING8_ENTRY_TO_MAP_TEST_STRING_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl AppendString8EntryToMapTest<VectorWasmType> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const APPEND_STRING8_ENTRY_TO_MAP_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_2<T> {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTest<T>),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTest<T>),
    pub set_up: unsafe fn(*mut AppendString8EntryToMapTest<T>),
    pub tear_down: unsafe fn(*mut AppendString8EntryToMapTest<T>),
    pub test_body: unsafe fn(*mut AppendString8EntryToMapTest<T>),
    pub setup: unsafe fn(*mut AppendString8EntryToMapTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_STRING_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTest_2<basic_string<i8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTest_2::<basic_string<i8>> {
        destroy: AppendString8EntryToMapTest::<basic_string<i8>>::destroy,
        delete: |p0| unsafe {
            AppendString8EntryToMapTest::<basic_string<i8>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTest_2<VectorWasmType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTest_2::<VectorWasmType> {
        destroy: AppendString8EntryToMapTest::<VectorWasmType>::destroy,
        delete: |p0| unsafe {
            AppendString8EntryToMapTest::<VectorWasmType>::destroy(p0);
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
pub struct AppendString8EntryToMapTestAppendsEntrySuccessfullyTest {
    pub base: Test,
}

impl AppendString8EntryToMapTestAppendsEntrySuccessfullyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let payload_len: u8 = 12;
        rt::object!(
            bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf] as *const [u8; 7] as *const u8,
                __size: 7
            })
        ); // map start
        let pos_before_payload = VectorWasmType::size(bytes).wrapping_sub(1);
        encode_string8(span_from(c"key".as_ptr()), bytes);
        encode_string8(span_from(c"value".as_ptr()), bytes);
        VectorWasmType::push_back_move_move_4(bytes, 0xff); // A perfectly fine cbor message.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, usize>(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - pos_before_payload".as_ptr(),
                &raw const payload_len,
                &VectorWasmType::size(bytes).wrapping_sub(pos_before_payload),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(
            VectorWasmType,
            msg = VectorWasmType::construct_with_first_first_5::<__wrap_iter<*mut u8>>(
                VectorWasmType::begin(bytes),
                VectorWasmType::end(bytes)
            )
        );
        let mut status = append_string8_entry_to_cbor_map(span_from(c"foo".as_ptr()), span_from(c"bar".as_ptr()), msg);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span_from_vector::<u8>(msg), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 28], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"{\\\"key\\\":\\\"value\\\",\\\"foo\\\":\\\"bar\\\"}\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"{\"key\":\"value\",\"foo\":\"bar\"}\0"),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1373,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1374,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_APPENDS_ENTRY_SUCCESSFULLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_append_string8_entry_to_map_test_appends_entry_successfully_test_test_info() {
    *APPEND_STRING8_ENTRY_TO_MAP_TEST_APPENDS_ENTRY_SUCCESSFULLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAppendString8EntryToMapTestAppendsEntrySuccessfullyTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AppendString8EntryToMapTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"AppendsEntrySuccessfully".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1354,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1354,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1354,
            ),
            UniquePtrAppendString8EntryToMapTestAppendsEntrySuccessfullyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AppendString8EntryToMapTestAppendsEntrySuccessfullyTest>>(TestFactoryImplVtable::<AppendString8EntryToMapTestAppendsEntrySuccessfullyTest>::new_append_string8_entry_to_map_test_appends_entry_successfully_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AppendString8EntryToMapTestAppendsEntrySuccessfullyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const APPEND_STRING8_ENTRY_TO_MAP_TEST_APPENDS_ENTRY_SUCCESSFULLY_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTestAppendsEntrySuccessfullyTestVtable {
        destroy: AppendString8EntryToMapTestAppendsEntrySuccessfullyTest::destroy,
        delete: |p0| unsafe {
            AppendString8EntryToMapTestAppendsEntrySuccessfullyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AppendString8EntryToMapTestAppendsEntrySuccessfullyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTestAppendThreeEntriesTestVtable<gtest_TypeParam_> {
    pub base: AppendString8EntryToMapTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl AppendString8EntryToMapTestAppendThreeEntriesTestVtable<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AppendString8EntryToMapTest::<basic_string<i8>>::construct(
            this as *mut AppendString8EntryToMapTest<basic_string<i8>>,
        );
        (*this).base.base.vptr =
            &raw const APPEND_STRING8_ENTRY_TO_MAP_TEST_APPEND_THREE_ENTRIES_TEST_STRING_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            encoded = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()]
                    as *const [u8; 8] as *const u8,
                __size: 8
            })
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
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key\"), SpanFrom(\"value\"), &encoded)".as_ptr(),
                    &append_string8_entry_to_cbor_map(
                        span_from(c"key".as_ptr()),
                        span_from(c"value".as_ptr()),
                        encoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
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
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key1\"), SpanFrom(\"value1\"), &encoded)".as_ptr(),
                    &append_string8_entry_to_cbor_map(
                        span_from(c"key1".as_ptr()),
                        span_from(c"value1".as_ptr()),
                        encoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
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
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key2\"), SpanFrom(\"value2\"), &encoded)".as_ptr(),
                    &append_string8_entry_to_cbor_map(
                        span_from(c"key2".as_ptr()),
                        span_from(c"value2".as_ptr()),
                        encoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(
            basic_string<i8>,
            msg = <basic_string<i8>>::construct_with_first::<__wrap_iter<*mut u8>, ()>(
                VectorWasmType::begin(encoded),
                VectorWasmType::end(encoded),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span_from_string(msg), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 48], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"{\\\"key\\\":\\\"value\\\",\\\"key1\\\":\\\"value1\\\",\\\"key2\\\":\\\"value2\\\"}\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"{\"key\":\"value\",\"key1\":\"value1\",\"key2\":\"value2\"}\0"),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1395,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AppendString8EntryToMapTest::<basic_string<i8>>::destroy(
            this as *mut AppendString8EntryToMapTest<basic_string<i8>>,
        );
    }
}

impl AppendString8EntryToMapTestAppendThreeEntriesTestVtable<VectorWasmType> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AppendString8EntryToMapTest::<VectorWasmType>::construct(
            this as *mut AppendString8EntryToMapTest<VectorWasmType>,
        );
        (*this).base.base.vptr =
            &raw const APPEND_STRING8_ENTRY_TO_MAP_TEST_APPEND_THREE_ENTRIES_TEST_U8_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            encoded = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()]
                    as *const [u8; 8] as *const u8,
                __size: 8
            })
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
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key\"), SpanFrom(\"value\"), &encoded)".as_ptr(),
                    &append_string8_entry_to_cbor_map(
                        span_from(c"key".as_ptr()),
                        span_from(c"value".as_ptr()),
                        encoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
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
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key1\"), SpanFrom(\"value1\"), &encoded)".as_ptr(),
                    &append_string8_entry_to_cbor_map(
                        span_from(c"key1".as_ptr()),
                        span_from(c"value1".as_ptr()),
                        encoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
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
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key2\"), SpanFrom(\"value2\"), &encoded)".as_ptr(),
                    &append_string8_entry_to_cbor_map(
                        span_from(c"key2".as_ptr()),
                        span_from(c"value2".as_ptr()),
                        encoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(
            VectorWasmType,
            msg = VectorWasmType::construct_with_first_first_5::<__wrap_iter<*mut u8>>(
                VectorWasmType::begin(encoded),
                VectorWasmType::end(encoded)
            )
        );
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, json_writer = new_json_encoder_string(out, &raw mut status));
        parse_cbor(span_from_vector::<u8>(msg), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 48], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"{\\\"key\\\":\\\"value\\\",\\\"key1\\\":\\\"value1\\\",\\\"key2\\\":\\\"value2\\\"}\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"{\"key\":\"value\",\"key1\":\"value1\",\"key2\":\"value2\"}\0"),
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1395,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AppendString8EntryToMapTest::<VectorWasmType>::destroy(
            this as *mut AppendString8EntryToMapTest<VectorWasmType>,
        );
    }
}

pub static GTEST_APPEND_STRING8_ENTRY_TO_MAP_TEST_APPEND_THREE_ENTRIES_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_append_string8_entry_to_map_test_append_three_entries_registered() {
    *GTEST_APPEND_STRING8_ENTRY_TO_MAP_TEST_APPEND_THREE_ENTRIES_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesString>::register_u8(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    1377,
                );
                t_2.live()
            },
            c"AppendString8EntryToMapTest".as_ptr(),
            c"AppendThreeEntries".as_ptr(),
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
pub struct AppendString8EntryToMapTestAppendThreeEntriesTestVtable_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTestAppendThreeEntriesTestVtable<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTestAppendThreeEntriesTestVtable<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut AppendString8EntryToMapTestAppendThreeEntriesTestVtable<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut AppendString8EntryToMapTestAppendThreeEntriesTestVtable<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut AppendString8EntryToMapTestAppendThreeEntriesTestVtable<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut AppendString8EntryToMapTestAppendThreeEntriesTestVtable<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_APPEND_THREE_ENTRIES_TEST_STRING_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTestAppendThreeEntriesTestVtable_2<basic_string<i8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTestAppendThreeEntriesTestVtable_2::<basic_string<i8>> {
        destroy: AppendString8EntryToMapTestAppendThreeEntriesTestVtable::<basic_string<i8>>::destroy,
        delete: |p0| unsafe {
            AppendString8EntryToMapTestAppendThreeEntriesTestVtable::<basic_string<i8>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AppendString8EntryToMapTestAppendThreeEntriesTestVtable::<basic_string<i8>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_APPEND_THREE_ENTRIES_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTestAppendThreeEntriesTestVtable_2<VectorWasmType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTestAppendThreeEntriesTestVtable_2::<VectorWasmType> {
        destroy: AppendString8EntryToMapTestAppendThreeEntriesTestVtable::<VectorWasmType>::destroy,
        delete: |p0| unsafe {
            AppendString8EntryToMapTestAppendThreeEntriesTestVtable::<VectorWasmType>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AppendString8EntryToMapTestAppendThreeEntriesTestVtable::<VectorWasmType>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTestMapStartExpectedErrorTest {
    pub base: Test,
}

impl AppendString8EntryToMapTestMapStartExpectedErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            msg = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 1, encode_indefinite_length_array_start()] as *const [u8; 7]
                    as *const u8,
                __size: 7
            })
        );
        let status = append_string8_entry_to_cbor_map(span_from(c"key".as_ptr()), span_from(c"value".as_ptr()), msg);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_MAP_START_EXPECTED, 6);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_START_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_append_string8_entry_to_map_test_map_start_expected_error_test_test_info() {
    *APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_START_EXPECTED_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAppendString8EntryToMapTestMapStartExpectedErrorTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AppendString8EntryToMapTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"MapStartExpected_Error".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1399,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1399,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1399,
            ),
            UniquePtrAppendString8EntryToMapTestMapStartExpectedErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AppendString8EntryToMapTestMapStartExpectedErrorTest>>(TestFactoryImplVtable::<AppendString8EntryToMapTestMapStartExpectedErrorTest>::new_append_string8_entry_to_map_test_map_start_expected_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AppendString8EntryToMapTestMapStartExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_START_EXPECTED_ERROR_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTestMapStartExpectedErrorTestVtable {
        destroy: AppendString8EntryToMapTestMapStartExpectedErrorTest::destroy,
        delete: |p0| unsafe {
            AppendString8EntryToMapTestMapStartExpectedErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AppendString8EntryToMapTestMapStartExpectedErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTestMapStopExpectedErrorTest {
    pub base: Test,
}

impl AppendString8EntryToMapTestMapStopExpectedErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            msg = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), 42] as *const [u8; 8]
                    as *const u8,
                __size: 8
            })
        );
        let status = append_string8_entry_to_cbor_map(span_from(c"key".as_ptr()), span_from(c"value".as_ptr()), msg);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::CBOR_MAP_STOP_EXPECTED, 7);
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_STOP_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_append_string8_entry_to_map_test_map_stop_expected_error_test_test_info() {
    *APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_STOP_EXPECTED_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAppendString8EntryToMapTestMapStopExpectedErrorTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AppendString8EntryToMapTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"MapStopExpected_Error".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1407,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1407,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1407,
            ),
            UniquePtrAppendString8EntryToMapTestMapStopExpectedErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AppendString8EntryToMapTestMapStopExpectedErrorTest>>(TestFactoryImplVtable::<AppendString8EntryToMapTestMapStopExpectedErrorTest>::new_append_string8_entry_to_map_test_map_stop_expected_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AppendString8EntryToMapTestMapStopExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_STOP_EXPECTED_ERROR_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTestMapStopExpectedErrorTestVtable {
        destroy: AppendString8EntryToMapTestMapStopExpectedErrorTest::destroy,
        delete: |p0| unsafe {
            AppendString8EntryToMapTestMapStopExpectedErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AppendString8EntryToMapTestMapStopExpectedErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTestInvalidEnvelopeErrorTest {
    pub base: Test,
}

impl AppendString8EntryToMapTestInvalidEnvelopeErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // Second byte is wrong.
            rt::object!(
                msg = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                    __begin: &[0x5au8, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop(), 0]
                        as *const [u8; 8] as *const u8,
                    __size: 8
                })
            );
            let status =
                append_string8_entry_to_cbor_map(span_from(c"key".as_ptr()), span_from(c"value".as_ptr()), msg);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is(t.p(), Error::CBOR_INVALID_ENVELOPE, 0);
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1421,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            // Second byte is wrong.
            rt::object!(
                msg = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                    __begin: &[0xd8u8, 0x7a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()]
                        as *const [u8; 8] as *const u8,
                    __size: 8
                })
            );
            let status =
                append_string8_entry_to_cbor_map(span_from(c"key".as_ptr()), span_from(c"value".as_ptr()), msg);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is(t.p(), Error::CBOR_INVALID_ENVELOPE, 1);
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1428,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            // Invalid envelope size example.
            rt::object!(
                msg = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                    __begin: &[0xd8u8, 0x5a, 0, 0, 0, 3, encode_indefinite_length_map_start(), encode_stop()]
                        as *const [u8; 8] as *const u8,
                    __size: 8
                })
            );
            let status =
                append_string8_entry_to_cbor_map(span_from(c"key".as_ptr()), span_from(c"value".as_ptr()), msg);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is(t.p(), Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, 8);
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1437,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            // Invalid envelope size example.
            rt::object!(
                msg = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                    __begin: &[0xd8u8, 0x5a, 0, 0, 0, 1, encode_indefinite_length_map_start(), encode_stop()]
                        as *const [u8; 8] as *const u8,
                    __size: 8
                })
            );
            let status =
                append_string8_entry_to_cbor_map(span_from(c"key".as_ptr()), span_from(c"value".as_ptr()), msg);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is(t.p(), Error::CBOR_INVALID_ENVELOPE, 0);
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
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1445,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_INVALID_ENVELOPE_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_append_string8_entry_to_map_test_invalid_envelope_error_test_test_info() {
    *APPEND_STRING8_ENTRY_TO_MAP_TEST_INVALID_ENVELOPE_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAppendString8EntryToMapTestInvalidEnvelopeErrorTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AppendString8EntryToMapTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"InvalidEnvelope_Error".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1415,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1415,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1415,
            ),
            UniquePtrAppendString8EntryToMapTestInvalidEnvelopeErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AppendString8EntryToMapTestInvalidEnvelopeErrorTest>>(TestFactoryImplVtable::<AppendString8EntryToMapTestInvalidEnvelopeErrorTest>::new_append_string8_entry_to_map_test_invalid_envelope_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AppendString8EntryToMapTestInvalidEnvelopeErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const APPEND_STRING8_ENTRY_TO_MAP_TEST_INVALID_ENVELOPE_ERROR_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTestInvalidEnvelopeErrorTestVtable {
        destroy: AppendString8EntryToMapTestInvalidEnvelopeErrorTest::destroy,
        delete: |p0| unsafe {
            AppendString8EntryToMapTestInvalidEnvelopeErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AppendString8EntryToMapTestInvalidEnvelopeErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl GetString8ValueFromMapTestHandlesEmptyStringKeyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            encoded = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()]
                    as *const [u8; 8] as *const u8,
                __size: 8
            })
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
                    c"AppendString8EntryToCBORMap(SpanFrom(\"\"), SpanFrom(\"value1\"), &encoded)".as_ptr(),
                    &append_string8_entry_to_cbor_map(
                        span_from(rt::EMPTY.as_ptr()),
                        span_from(c"value1".as_ptr()),
                        encoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1458,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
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
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key2\"), SpanFrom(\"value2\"), &encoded)".as_ptr(),
                    &append_string8_entry_to_cbor_map(
                        span_from(c"key2".as_ptr()),
                        span_from(c"value2".as_ptr()),
                        encoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1461,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let result1 = get_string8_value_from_map(span_from_vector::<u8>(encoded), span_from(rt::EMPTY.as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 7], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"value1\"".as_ptr(),
                    c"std::string(result1.begin(), result1.end())".as_ptr(),
                    rt::literal(b"value1\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            result1.begin(),
                            result1.end(),
                            rt::zeroed!(allocator<i8>),
                        );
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1465,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let result2 = get_string8_value_from_map(span_from_vector::<u8>(encoded), span_from(c"key2".as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 7], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"value2\"".as_ptr(),
                    c"std::string(result2.begin(), result2.end())".as_ptr(),
                    rt::literal(b"value2\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            result2.begin(),
                            result2.end(),
                            rt::zeroed!(allocator<i8>),
                        );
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1469,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_STRING_KEY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_handles_empty_string_key_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_STRING_KEY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGetString8ValueFromMapTestHandlesEmptyStringKeyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlesEmptyStringKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1453,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1453,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1453,
            ),
            UniquePtrGetString8ValueFromMapTestHandlesEmptyStringKeyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GetString8ValueFromMapTestHandlesEmptyStringKeyTest>>(TestFactoryImplVtable::<GetString8ValueFromMapTestHandlesEmptyStringKeyTest>::new_get_string8_value_from_map_test_handles_empty_string_key_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTestHandlesEmptyStringKeyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_STRING_KEY_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        // =============================================================================
        // cbor::get_string8_value_from_map
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTestHandlesEmptyStringKeyTestVtable {
        destroy: GetString8ValueFromMapTestHandlesEmptyStringKeyTest::destroy,
        delete: |p0| unsafe {
            GetString8ValueFromMapTestHandlesEmptyStringKeyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GetString8ValueFromMapTestHandlesEmptyStringKeyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestExtractsValueSuccessfullyTest {
    pub base: Test,
}

impl GetString8ValueFromMapTestExtractsValueSuccessfullyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            encoded = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()]
                    as *const [u8; 8] as *const u8,
                __size: 8
            })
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
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key1\"), SpanFrom(\"value1\"), &encoded)".as_ptr(),
                    &append_string8_entry_to_cbor_map(
                        span_from(c"key1".as_ptr()),
                        span_from(c"value1".as_ptr()),
                        encoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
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
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key2\"), SpanFrom(\"value2\"), &encoded)".as_ptr(),
                    &append_string8_entry_to_cbor_map(
                        span_from(c"key2".as_ptr()),
                        span_from(c"value2".as_ptr()),
                        encoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1480,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let result1 = get_string8_value_from_map(span_from_vector::<u8>(encoded), span_from(c"key1".as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 7], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"value1\"".as_ptr(),
                    c"std::string(result1.begin(), result1.end())".as_ptr(),
                    rt::literal(b"value1\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            result1.begin(),
                            result1.end(),
                            rt::zeroed!(allocator<i8>),
                        );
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1484,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let result2 = get_string8_value_from_map(span_from_vector::<u8>(encoded), span_from(c"key2".as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 7], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"value2\"".as_ptr(),
                    c"std::string(result2.begin(), result2.end())".as_ptr(),
                    rt::literal(b"value2\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            result2.begin(),
                            result2.end(),
                            rt::zeroed!(allocator<i8>),
                        );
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1488,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_EXTRACTS_VALUE_SUCCESSFULLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_extracts_value_successfully_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_EXTRACTS_VALUE_SUCCESSFULLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGetString8ValueFromMapTestExtractsValueSuccessfullyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExtractsValueSuccessfully".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1472,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1472,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1472,
            ),
            UniquePtrGetString8ValueFromMapTestExtractsValueSuccessfullyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GetString8ValueFromMapTestExtractsValueSuccessfullyTest>>(TestFactoryImplVtable::<GetString8ValueFromMapTestExtractsValueSuccessfullyTest>::new_get_string8_value_from_map_test_extracts_value_successfully_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTestExtractsValueSuccessfullyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const GET_STRING8_VALUE_FROM_MAP_TEST_EXTRACTS_VALUE_SUCCESSFULLY_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTestExtractsValueSuccessfullyTestVtable {
        destroy: GetString8ValueFromMapTestExtractsValueSuccessfullyTest::destroy,
        delete: |p0| unsafe {
            GetString8ValueFromMapTestExtractsValueSuccessfullyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GetString8ValueFromMapTestExtractsValueSuccessfullyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestHandlesMissingKeyTest {
    pub base: Test,
}

impl GetString8ValueFromMapTestHandlesMissingKeyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            encoded = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()]
                    as *const [u8; 8] as *const u8,
                __size: 8
            })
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
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key1\"), SpanFrom(\"value1\"), &encoded)".as_ptr(),
                    &append_string8_entry_to_cbor_map(
                        span_from(c"key1".as_ptr()),
                        span_from(c"value1".as_ptr()),
                        encoded,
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1496,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let result = get_string8_value_from_map(span_from_vector::<u8>(encoded), span_from(c"missing_key".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1500,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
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
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_MISSING_KEY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_handles_missing_key_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_MISSING_KEY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGetString8ValueFromMapTestHandlesMissingKeyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlesMissingKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1491,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1491,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1491,
            ),
            UniquePtrGetString8ValueFromMapTestHandlesMissingKeyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GetString8ValueFromMapTestHandlesMissingKeyTest>>(TestFactoryImplVtable::<GetString8ValueFromMapTestHandlesMissingKeyTest>::new_get_string8_value_from_map_test_handles_missing_key_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTestHandlesMissingKeyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_MISSING_KEY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTestHandlesMissingKeyTestVtable {
        destroy: GetString8ValueFromMapTestHandlesMissingKeyTest::destroy,
        delete: |p0| unsafe {
            GetString8ValueFromMapTestHandlesMissingKeyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GetString8ValueFromMapTestHandlesMissingKeyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest {
    pub base: Test,
}

impl GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"int_key".as_ptr()), &raw mut encoded);
        encode_int32(42, &raw mut encoded);
        encode_string8(span_from(c"string_key".as_ptr()), &raw mut encoded);
        encode_string8(span_from(c"string_value".as_ptr()), &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut encoded);
        let result1 =
            get_string8_value_from_map(span_from_vector::<u8>(&raw const encoded), span_from(c"int_key".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result1.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1520,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result1.empty()".as_ptr(),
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
        let result2 =
            get_string8_value_from_map(span_from_vector::<u8>(&raw const encoded), span_from(c"string_key".as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 13], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"string_value\"".as_ptr(),
                    c"std::string(result2.begin(), result2.end())".as_ptr(),
                    rt::literal(b"string_value\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            result2.begin(),
                            result2.end(),
                            rt::zeroed!(allocator<i8>),
                        );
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1524,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_NON_STRING_VALUES_GRACEFULLY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_handles_non_string_values_gracefully_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_NON_STRING_VALUES_GRACEFULLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlesNonStringValuesGracefully".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1503,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1503,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1503,
            ),
            UniquePtrGetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest>>(TestFactoryImplVtable::<GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest>::new_get_string8_value_from_map_test_handles_non_string_values_gracefully_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_NON_STRING_VALUES_GRACEFULLY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTestVtable {
        destroy: GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest::destroy,
        delete: |p0| unsafe {
            GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestHandlesErrorValueTest {
    pub base: Test,
}

impl GetString8ValueFromMapTestHandlesErrorValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Envelope with 2 bytes of content:
        // [Map Start (0xbf), String Start length 1 (0x61)].
        // The string key is truncated (missing its data byte), which triggers
        // CBORTokenTag::ERROR_VALUE.
        rt::object!(
            encoded = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    0xd8u8,
                    0x5a,
                    0,
                    0,
                    0,
                    2,
                    encode_indefinite_length_map_start(),
                    /* major type 3 (string), additional info 1 (length 1) */ 0x61
                ] as *const [u8; 8] as *const u8,
                __size: 8
            })
        );
        // Without the fix for the infinite loop, this call would never return.
        let result = get_string8_value_from_map(span_from_vector::<u8>(encoded), span_from(c"key".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1541,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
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
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_ERROR_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_handles_error_value_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_ERROR_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGetString8ValueFromMapTestHandlesErrorValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlesErrorValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1527,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1527,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1527,
            ),
            UniquePtrGetString8ValueFromMapTestHandlesErrorValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GetString8ValueFromMapTestHandlesErrorValueTest>>(TestFactoryImplVtable::<GetString8ValueFromMapTestHandlesErrorValueTest>::new_get_string8_value_from_map_test_handles_error_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTestHandlesErrorValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_ERROR_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTestHandlesErrorValueTestVtable {
        destroy: GetString8ValueFromMapTestHandlesErrorValueTest::destroy,
        delete: |p0| unsafe {
            GetString8ValueFromMapTestHandlesErrorValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GetString8ValueFromMapTestHandlesErrorValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestRejectsDuplicateKeysTest {
    pub base: Test,
}

impl GetString8ValueFromMapTestRejectsDuplicateKeysTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"key".as_ptr()), &raw mut encoded);
        encode_string8(span_from(c"value1".as_ptr()), &raw mut encoded);
        encode_string8(span_from(c"key".as_ptr()), &raw mut encoded);
        encode_string8(span_from(c"value2".as_ptr()), &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut encoded);
        let result = get_string8_value_from_map(span_from_vector::<u8>(&raw const encoded), span_from(c"key".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1561,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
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
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_DUPLICATE_KEYS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_rejects_duplicate_keys_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_DUPLICATE_KEYS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGetString8ValueFromMapTestRejectsDuplicateKeysTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RejectsDuplicateKeys".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1544,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1544,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1544,
            ),
            UniquePtrGetString8ValueFromMapTestRejectsDuplicateKeysTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GetString8ValueFromMapTestRejectsDuplicateKeysTest>>(TestFactoryImplVtable::<GetString8ValueFromMapTestRejectsDuplicateKeysTest>::new_get_string8_value_from_map_test_rejects_duplicate_keys_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTestRejectsDuplicateKeysTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_DUPLICATE_KEYS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTestRejectsDuplicateKeysTestVtable {
        destroy: GetString8ValueFromMapTestRejectsDuplicateKeysTest::destroy,
        delete: |p0| unsafe {
            GetString8ValueFromMapTestRejectsDuplicateKeysTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GetString8ValueFromMapTestRejectsDuplicateKeysTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestRejectsNestedStructuresTest {
    pub base: Test,
}

impl GetString8ValueFromMapTestRejectsNestedStructuresTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"fake".as_ptr()), &raw mut encoded);
        // Nested map: {"key": "spoofed"}
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"key".as_ptr()), &raw mut encoded);
        encode_string8(span_from(c"spoofed".as_ptr()), &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut encoded);
        let result = get_string8_value_from_map(span_from_vector::<u8>(&raw const encoded), span_from(c"key".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1582,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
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
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_NESTED_STRUCTURES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_rejects_nested_structures_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_NESTED_STRUCTURES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGetString8ValueFromMapTestRejectsNestedStructuresTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RejectsNestedStructures".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1564,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1564,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1564,
            ),
            UniquePtrGetString8ValueFromMapTestRejectsNestedStructuresTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GetString8ValueFromMapTestRejectsNestedStructuresTest>>(TestFactoryImplVtable::<GetString8ValueFromMapTestRejectsNestedStructuresTest>::new_get_string8_value_from_map_test_rejects_nested_structures_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTestRejectsNestedStructuresTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_NESTED_STRUCTURES_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTestRejectsNestedStructuresTestVtable {
        destroy: GetString8ValueFromMapTestRejectsNestedStructuresTest::destroy,
        delete: |p0| unsafe {
            GetString8ValueFromMapTestRejectsNestedStructuresTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GetString8ValueFromMapTestRejectsNestedStructuresTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestRejectsString16ValuesTest {
    pub base: Test,
}

impl GetString8ValueFromMapTestRejectsString16ValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"key".as_ptr()), &raw mut encoded);
        // "value16" in UTF-16LE
        rt::object!(
            value16 = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[b'v' as u16, b'a' as u16, b'l' as u16, b'u' as u16, b'e' as u16, b'1' as u16, b'6' as u16]
                    as *const [u16; 7] as *const u16,
                __size: 7
            })
        );
        encode_string16(span_from_vector::<u16>(value16), &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut encoded);
        let result = get_string8_value_from_map(span_from_vector::<u8>(&raw const encoded), span_from(c"key".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1601,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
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
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_STRING16_VALUES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_rejects_string16_values_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_STRING16_VALUES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGetString8ValueFromMapTestRejectsString16ValuesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RejectsString16Values".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1585,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1585,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1585,
            ),
            UniquePtrGetString8ValueFromMapTestRejectsString16ValuesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GetString8ValueFromMapTestRejectsString16ValuesTest>>(TestFactoryImplVtable::<GetString8ValueFromMapTestRejectsString16ValuesTest>::new_get_string8_value_from_map_test_rejects_string16_values_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTestRejectsString16ValuesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_STRING16_VALUES_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTestRejectsString16ValuesTestVtable {
        destroy: GetString8ValueFromMapTestRejectsString16ValuesTest::destroy,
        delete: |p0| unsafe {
            GetString8ValueFromMapTestRejectsString16ValuesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GetString8ValueFromMapTestRejectsString16ValuesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest {
    pub base: Test,
}

impl GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"key".as_ptr()), &raw mut encoded);
        encode_string8(span_from(rt::EMPTY.as_ptr()), &raw mut encoded);
        encode_string8(span_from(c"key".as_ptr()), &raw mut encoded);
        encode_string8(span_from(c"value2".as_ptr()), &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut encoded);
        let result = get_string8_value_from_map(span_from_vector::<u8>(&raw const encoded), span_from(c"key".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1621,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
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
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_VALUES_WITH_DUPLICATES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_handles_empty_values_with_duplicates_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_VALUES_WITH_DUPLICATES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlesEmptyValuesWithDuplicates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1604,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1604,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1604,
            ),
            UniquePtrGetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest>>(TestFactoryImplVtable::<GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest>::new_get_string8_value_from_map_test_handles_empty_values_with_duplicates_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_VALUES_WITH_DUPLICATES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTestVtable {
        destroy: GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest::destroy,
        delete: |p0| unsafe {
            GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestRejectsTruncatedMapTest {
    pub base: Test,
}

impl GetString8ValueFromMapTestRejectsTruncatedMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"key".as_ptr()), &raw mut encoded);
        // Missing value here.

        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut encoded);
        let result = get_string8_value_from_map(span_from_vector::<u8>(&raw const encoded), span_from(c"key".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1638,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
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
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_TRUNCATED_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_rejects_truncated_map_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_TRUNCATED_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGetString8ValueFromMapTestRejectsTruncatedMapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RejectsTruncatedMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1624,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1624,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1624,
            ),
            UniquePtrGetString8ValueFromMapTestRejectsTruncatedMapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GetString8ValueFromMapTestRejectsTruncatedMapTest>>(TestFactoryImplVtable::<GetString8ValueFromMapTestRejectsTruncatedMapTest>::new_get_string8_value_from_map_test_rejects_truncated_map_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTestRejectsTruncatedMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_TRUNCATED_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTestRejectsTruncatedMapTestVtable {
        destroy: GetString8ValueFromMapTestRejectsTruncatedMapTest::destroy,
        delete: |p0| unsafe {
            GetString8ValueFromMapTestRejectsTruncatedMapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GetString8ValueFromMapTestRejectsTruncatedMapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestInvalidMessageTest {
    pub base: Test,
}

impl GetString8ValueFromMapTestInvalidMessageTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            msg = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), 42] as *const [u8; 8]
                    as *const u8,
                __size: 8
            })
        );
        let result = get_string8_value_from_map(span_from_vector::<u8>(msg), span_from(c"key".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1645,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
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
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_INVALID_MESSAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_invalid_message_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_INVALID_MESSAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGetString8ValueFromMapTestInvalidMessageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1641,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1641,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1641,
            ),
            UniquePtrGetString8ValueFromMapTestInvalidMessageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GetString8ValueFromMapTestInvalidMessageTest>>(TestFactoryImplVtable::<GetString8ValueFromMapTestInvalidMessageTest>::new_get_string8_value_from_map_test_invalid_message_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTestInvalidMessageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GET_STRING8_VALUE_FROM_MAP_TEST_INVALID_MESSAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTestInvalidMessageTestVtable {
        destroy: GetString8ValueFromMapTestInvalidMessageTest::destroy,
        delete: |p0| unsafe {
            GetString8ValueFromMapTestInvalidMessageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GetString8ValueFromMapTestInvalidMessageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestFindsKeySuccessfullyTest {
    pub base: Test,
}

impl HasKeyInMapTestFindsKeySuccessfullyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"key1".as_ptr()), &raw mut encoded);
        encode_string8(span_from(c"value1".as_ptr()), &raw mut encoded);
        encode_string8(span_from(c"key2".as_ptr()), &raw mut encoded);
        encode_int32(42, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut encoded);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"key1".as_ptr())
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1663,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key1\"))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"key2".as_ptr())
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1664,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key2\"))".as_ptr(),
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
    }
}

pub static HAS_KEY_IN_MAP_TEST_FINDS_KEY_SUCCESSFULLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_finds_key_successfully_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_FINDS_KEY_SUCCESSFULLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHasKeyInMapTestFindsKeySuccessfullyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FindsKeySuccessfully".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1648,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1648,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1648,
            ),
            UniquePtrHasKeyInMapTestFindsKeySuccessfullyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HasKeyInMapTestFindsKeySuccessfullyTest>>(TestFactoryImplVtable::<HasKeyInMapTestFindsKeySuccessfullyTest>::new_has_key_in_map_test_finds_key_successfully_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTestFindsKeySuccessfullyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HAS_KEY_IN_MAP_TEST_FINDS_KEY_SUCCESSFULLY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: HasKeyInMapTestFindsKeySuccessfullyTestVtable {
        destroy: HasKeyInMapTestFindsKeySuccessfullyTest::destroy,
        delete: |p0| unsafe {
            HasKeyInMapTestFindsKeySuccessfullyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HasKeyInMapTestFindsKeySuccessfullyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestHandlesMissingKeyTest {
    pub base: Test,
}

impl HasKeyInMapTestHandlesMissingKeyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"key1".as_ptr()), &raw mut encoded);
        encode_string8(span_from(c"value1".as_ptr()), &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut encoded);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"missing_key".as_ptr())
                    )),
                    expected_result: false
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1679,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"missing_key\"))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static HAS_KEY_IN_MAP_TEST_HANDLES_MISSING_KEY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_handles_missing_key_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_HANDLES_MISSING_KEY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHasKeyInMapTestHandlesMissingKeyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlesMissingKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1667,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1667,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1667,
            ),
            UniquePtrHasKeyInMapTestHandlesMissingKeyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HasKeyInMapTestHandlesMissingKeyTest>>(TestFactoryImplVtable::<HasKeyInMapTestHandlesMissingKeyTest>::new_has_key_in_map_test_handles_missing_key_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTestHandlesMissingKeyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HAS_KEY_IN_MAP_TEST_HANDLES_MISSING_KEY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: HasKeyInMapTestHandlesMissingKeyTestVtable {
        destroy: HasKeyInMapTestHandlesMissingKeyTest::destroy,
        delete: |p0| unsafe {
            HasKeyInMapTestHandlesMissingKeyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HasKeyInMapTestHandlesMissingKeyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestWorksWithVariousValueTypesTest {
    pub base: Test,
}

impl HasKeyInMapTestWorksWithVariousValueTypesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"string_key".as_ptr()), &raw mut encoded);
        encode_string8(span_from(c"value".as_ptr()), &raw mut encoded);
        encode_string8(span_from(c"int_key".as_ptr()), &raw mut encoded);
        encode_int32(42, &raw mut encoded);
        encode_string8(span_from(c"double_key".as_ptr()), &raw mut encoded);
        encode_double(3.14, &raw mut encoded);
        encode_string8(span_from(c"bool_true_key".as_ptr()), &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_true());
        encode_string8(span_from(c"bool_false_key".as_ptr()), &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_false());
        encode_string8(span_from(c"null_key".as_ptr()), &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_null());
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut encoded);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"string_key".as_ptr())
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1709,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"string_key\"))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"int_key".as_ptr())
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1710,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"int_key\"))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"double_key".as_ptr())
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1711,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"double_key\"))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"bool_true_key".as_ptr())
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1712,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"bool_true_key\"))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"bool_false_key".as_ptr())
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1713,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"bool_false_key\"))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"null_key".as_ptr())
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1714,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"null_key\"))".as_ptr(),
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
    }
}

pub static HAS_KEY_IN_MAP_TEST_WORKS_WITH_VARIOUS_VALUE_TYPES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_works_with_various_value_types_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_WORKS_WITH_VARIOUS_VALUE_TYPES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHasKeyInMapTestWorksWithVariousValueTypesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WorksWithVariousValueTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1682,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1682,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1682,
            ),
            UniquePtrHasKeyInMapTestWorksWithVariousValueTypesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HasKeyInMapTestWorksWithVariousValueTypesTest>>(TestFactoryImplVtable::<HasKeyInMapTestWorksWithVariousValueTypesTest>::new_has_key_in_map_test_works_with_various_value_types_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTestWorksWithVariousValueTypesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HAS_KEY_IN_MAP_TEST_WORKS_WITH_VARIOUS_VALUE_TYPES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: HasKeyInMapTestWorksWithVariousValueTypesTestVtable {
        destroy: HasKeyInMapTestWorksWithVariousValueTypesTest::destroy,
        delete: |p0| unsafe {
            HasKeyInMapTestWorksWithVariousValueTypesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HasKeyInMapTestWorksWithVariousValueTypesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestHandlesErrorValueTest {
    pub base: Test,
}

impl HasKeyInMapTestHandlesErrorValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Envelope with 2 bytes of content:
        // [Map Start (0xbf), String Start length 1 (0x61)].
        // The string key is truncated (missing its data byte), which triggers
        // CBORTokenTag::ERROR_VALUE.
        rt::object!(
            encoded = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    0xd8u8,
                    0x5a,
                    0,
                    0,
                    0,
                    2,
                    encode_indefinite_length_map_start(),
                    /* major type 3 (string), additional info 1 (length 1) */ 0x61
                ] as *const [u8; 8] as *const u8,
                __size: 8
            })
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(encoded),
                        span_from(c"key".as_ptr())
                    )),
                    expected_result: false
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1727,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key\"))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static HAS_KEY_IN_MAP_TEST_HANDLES_ERROR_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_handles_error_value_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_HANDLES_ERROR_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHasKeyInMapTestHandlesErrorValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlesErrorValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1717,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1717,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1717,
            ),
            UniquePtrHasKeyInMapTestHandlesErrorValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HasKeyInMapTestHandlesErrorValueTest>>(TestFactoryImplVtable::<HasKeyInMapTestHandlesErrorValueTest>::new_has_key_in_map_test_handles_error_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTestHandlesErrorValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HAS_KEY_IN_MAP_TEST_HANDLES_ERROR_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: HasKeyInMapTestHandlesErrorValueTestVtable {
        destroy: HasKeyInMapTestHandlesErrorValueTest::destroy,
        delete: |p0| unsafe {
            HasKeyInMapTestHandlesErrorValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HasKeyInMapTestHandlesErrorValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestAllowsDuplicateKeysTest {
    pub base: Test,
}

impl HasKeyInMapTestAllowsDuplicateKeysTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"key".as_ptr()), &raw mut encoded);
        encode_int32(42, &raw mut encoded);
        encode_string8(span_from(c"key".as_ptr()), &raw mut encoded);
        encode_int32(24, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut encoded);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"key".as_ptr())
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1745,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key\"))".as_ptr(),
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
    }
}

pub static HAS_KEY_IN_MAP_TEST_ALLOWS_DUPLICATE_KEYS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_allows_duplicate_keys_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_ALLOWS_DUPLICATE_KEYS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHasKeyInMapTestAllowsDuplicateKeysTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllowsDuplicateKeys".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1730,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1730,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1730,
            ),
            UniquePtrHasKeyInMapTestAllowsDuplicateKeysTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HasKeyInMapTestAllowsDuplicateKeysTest>>(TestFactoryImplVtable::<HasKeyInMapTestAllowsDuplicateKeysTest>::new_has_key_in_map_test_allows_duplicate_keys_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTestAllowsDuplicateKeysTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HAS_KEY_IN_MAP_TEST_ALLOWS_DUPLICATE_KEYS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: HasKeyInMapTestAllowsDuplicateKeysTestVtable {
        destroy: HasKeyInMapTestAllowsDuplicateKeysTest::destroy,
        delete: |p0| unsafe {
            HasKeyInMapTestAllowsDuplicateKeysTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HasKeyInMapTestAllowsDuplicateKeysTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestAllowsNestedStructuresTest {
    pub base: Test,
}

impl HasKeyInMapTestAllowsNestedStructuresTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"key1".as_ptr()), &raw mut encoded);
        // Start a nested map as value.
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"inner_key".as_ptr()), &raw mut encoded);
        encode_int32(42, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        encode_string8(span_from(c"key2".as_ptr()), &raw mut encoded);
        encode_int32(24, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut encoded);
        // We should find top-level keys even with nested structures.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"key1".as_ptr())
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1768,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key1\"))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"key2".as_ptr())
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1769,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key2\"))".as_ptr(),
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
        // We should NOT find keys that are inside nested structures (they are not
        // top-level).
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"inner_key".as_ptr())
                    )),
                    expected_result: false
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1773,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"inner_key\"))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static HAS_KEY_IN_MAP_TEST_ALLOWS_NESTED_STRUCTURES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_allows_nested_structures_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_ALLOWS_NESTED_STRUCTURES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHasKeyInMapTestAllowsNestedStructuresTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllowsNestedStructures".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1748,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1748,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1748,
            ),
            UniquePtrHasKeyInMapTestAllowsNestedStructuresTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HasKeyInMapTestAllowsNestedStructuresTest>>(TestFactoryImplVtable::<HasKeyInMapTestAllowsNestedStructuresTest>::new_has_key_in_map_test_allows_nested_structures_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTestAllowsNestedStructuresTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HAS_KEY_IN_MAP_TEST_ALLOWS_NESTED_STRUCTURES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: HasKeyInMapTestAllowsNestedStructuresTestVtable {
        destroy: HasKeyInMapTestAllowsNestedStructuresTest::destroy,
        delete: |p0| unsafe {
            HasKeyInMapTestAllowsNestedStructuresTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HasKeyInMapTestAllowsNestedStructuresTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestHandlesTruncationTest {
    pub base: Test,
}

impl HasKeyInMapTestHandlesTruncationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorWasmType, encoded = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut encoded);
        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_indefinite_length_map_start());
        encode_string8(span_from(c"key1".as_ptr()), &raw mut encoded);
        // Missing value here.
        // Truncated before we can write key2.

        VectorWasmType::push_back_move_move_4(&raw mut encoded, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut encoded);
        // "key1" is found because we return early on seeing the key.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"key1".as_ptr())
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1790,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key1\"))".as_ptr(),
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
        // "key2" is not found because it is not in the map (and map is truncated).
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(&raw const encoded),
                        span_from(c"key2".as_ptr())
                    )),
                    expected_result: false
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1793,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key2\"))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static HAS_KEY_IN_MAP_TEST_HANDLES_TRUNCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_handles_truncation_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_HANDLES_TRUNCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHasKeyInMapTestHandlesTruncationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlesTruncation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1776,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1776,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1776,
            ),
            UniquePtrHasKeyInMapTestHandlesTruncationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HasKeyInMapTestHandlesTruncationTest>>(TestFactoryImplVtable::<HasKeyInMapTestHandlesTruncationTest>::new_has_key_in_map_test_handles_truncation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTestHandlesTruncationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HAS_KEY_IN_MAP_TEST_HANDLES_TRUNCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: HasKeyInMapTestHandlesTruncationTestVtable {
        destroy: HasKeyInMapTestHandlesTruncationTest::destroy,
        delete: |p0| unsafe {
            HasKeyInMapTestHandlesTruncationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HasKeyInMapTestHandlesTruncationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestInvalidMessageTest {
    pub base: Test,
}

impl HasKeyInMapTestInvalidMessageTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            msg = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[0xd8u8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), 42] as *const [u8; 8]
                    as *const u8,
                __size: 8
            })
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_key_in_map(
                        span_from_vector::<u8>(msg),
                        span_from(c"key".as_ptr())
                    )),
                    expected_result: false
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
                            __data: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1799,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(msg), SpanFrom(\"key\"))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static HAS_KEY_IN_MAP_TEST_INVALID_MESSAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_invalid_message_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_INVALID_MESSAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHasKeyInMapTestInvalidMessageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1796,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1796,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1796,
            ),
            UniquePtrHasKeyInMapTestInvalidMessageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HasKeyInMapTestInvalidMessageTest>>(TestFactoryImplVtable::<HasKeyInMapTestInvalidMessageTest>::new_has_key_in_map_test_invalid_message_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTestInvalidMessageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HAS_KEY_IN_MAP_TEST_INVALID_MESSAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: HasKeyInMapTestInvalidMessageTestVtable {
        destroy: HasKeyInMapTestInvalidMessageTest::destroy,
        delete: |p0| unsafe {
            HasKeyInMapTestInvalidMessageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HasKeyInMapTestInvalidMessageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
