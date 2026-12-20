// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/cbor_test.cc

use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::vector::{vector_pair_string_string, vector_string};
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, string,
};
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::base::logging::CmpEQImpl_usize_u32;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_u16_afb8d, vector_EnvelopeEncoder, vector_f64, vector_i32, vector_u8,
};
use crate::src::copies::lib::array::array_u8_4;
use crate::src::copies::lib::initializer_list::{initializer_list_f64, initializer_list_i32, initializer_list_u8};
use crate::src::copies::lib::span::{span_const_u16, span_const_u8};
use crate::src::torque::copies::lib::initializer_list::initializer_list_pair_string_string;
use crate::test_::shared::copies::lib::initializer_list::initializer_list_u16;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_136b_712_5136b, __Cr_make_unique_5c2c_712_b5c2c, __Cr_make_unique_a039_712_0a039,
    __Cr_make_unique_d6fc_712_1fd25e45f6e2d6fc, __Cr_make_unique_dc09_712_9dc09, __Cr_unique_ptr_12a5_812a5,
    __Cr_unique_ptr_13de_813de, __Cr_unique_ptr_22e4_022e4, __Cr_unique_ptr_36a5_236a5, __Cr_unique_ptr_372e_e372e,
    __Cr_unique_ptr_52bd_73f1425ec8b452bd, __Cr_unique_ptr_5b9b_e5b9b, __Cr_unique_ptr_83b9_a83b9,
    __Cr_unique_ptr_8508_48508, __Cr_unique_ptr_8a62_98a62, __Cr_unique_ptr_c3ec_5c3ec, __Cr_unique_ptr_e916_2e916,
    make_unique_0151, make_unique_037e, make_unique_045a, make_unique_0741, make_unique_0827, make_unique_183b,
    make_unique_1914, make_unique_1c0b, make_unique_1ce9, make_unique_1f4c, make_unique_206c, make_unique_2644,
    make_unique_26c6, make_unique_2887, make_unique_2998, make_unique_2a5f, make_unique_2dac, make_unique_2ed4,
    make_unique_2f36, make_unique_323d, make_unique_335c, make_unique_368d, make_unique_370a, make_unique_3a98,
    make_unique_3ce5, make_unique_437a, make_unique_47f3, make_unique_4899, make_unique_4bbf, make_unique_51b2,
    make_unique_51bb, make_unique_5461, make_unique_586f, make_unique_5cfb, make_unique_5e39, make_unique_6eff,
    make_unique_742e, make_unique_79ae, make_unique_7b0f, make_unique_7b31, make_unique_83c9, make_unique_865a,
    make_unique_86bd, make_unique_88e3, make_unique_89c3, make_unique_9149, make_unique_9a1c, make_unique_9cbb,
    make_unique_a697, make_unique_a9d8, make_unique_adbf, make_unique_ae11, make_unique_b127, make_unique_b1db,
    make_unique_b7bc, make_unique_b853, make_unique_ba28, make_unique_bdc5, make_unique_c497, make_unique_cc50,
    make_unique_cc77, make_unique_cd59, make_unique_cdf4, make_unique_cf28, make_unique_daf5, make_unique_df67,
    make_unique_e7e0, make_unique_e7f0, make_unique_ef54, make_unique_f062, make_unique_f072, make_unique_f205,
    make_unique_f22f, make_unique_f287, make_unique_f388, make_unique_fac8, make_unique_fff2, unique_ptr_04c1,
    unique_ptr_053a, unique_ptr_05b9, unique_ptr_06f9, unique_ptr_078f, unique_ptr_0df6, unique_ptr_111e,
    unique_ptr_1860, unique_ptr_19fe, unique_ptr_1aa8, unique_ptr_2325, unique_ptr_2490, unique_ptr_2597,
    unique_ptr_2749, unique_ptr_2a1e, unique_ptr_3051, unique_ptr_3a1b, unique_ptr_4398, unique_ptr_4694,
    unique_ptr_47b9, unique_ptr_49bc, unique_ptr_4a3c, unique_ptr_4b8d, unique_ptr_4cc4, unique_ptr_4f39,
    unique_ptr_590a, unique_ptr_5d9a, unique_ptr_5e26, unique_ptr_636a, unique_ptr_695f, unique_ptr_69ab,
    unique_ptr_6c63, unique_ptr_6cd9, unique_ptr_6e91, unique_ptr_77f7, unique_ptr_7977, unique_ptr_7ea9,
    unique_ptr_843b, unique_ptr_923c, unique_ptr_936c, unique_ptr_990d, unique_ptr_9940, unique_ptr_9c2e,
    unique_ptr_9ed2, unique_ptr_a94d, unique_ptr_b589, unique_ptr_b8dd, unique_ptr_bb5c, unique_ptr_bc50,
    unique_ptr_c48d, unique_ptr_caa5, unique_ptr_cde5, unique_ptr_d1ff, unique_ptr_d59d, unique_ptr_d9b7,
    unique_ptr_dcfc, unique_ptr_dd49, unique_ptr_e170, unique_ptr_e323, unique_ptr_e43b, unique_ptr_e778,
    unique_ptr_eb7d, unique_ptr_ec75, unique_ptr_eeb5, unique_ptr_f0db, unique_ptr_f541, unique_ptr_f604,
    unique_ptr_fbac, unique_ptr_fd69, unique_ptr_fe11,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    __Cr_vector_TestCase_9bb8e, __Cr_vector_TestCase_a292e, __Cr_vector_TestCase_af2b2, __Cr_vector_TestCase_dd348,
};
use crate::test_::unittests::copies::lib::array::{
    array_u16_10, array_u8_1, array_u8_13, array_u8_15, array_u8_2, array_u8_20, array_u8_21, array_u8_5, array_u8_9,
};
use crate::test_::unittests::copies::lib::initializer_list::{
    std__initializer_list_TestCase_027be, std__initializer_list_TestCase_94462, std__initializer_list_TestCase_a04d9,
    std__initializer_list_TestCase_c6583,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreArrayMatcher_u16, ElementsAreArrayMatcher_u8, ElementsAreArray_array_u16_10,
    ElementsAreArray_array_u8_1, ElementsAreArray_array_u8_13, ElementsAreArray_array_u8_15,
    ElementsAreArray_array_u8_2, ElementsAreArray_array_u8_21, ElementsAreArray_array_u8_4,
    ElementsAreArray_array_u8_5, ElementsAreArray_array_u8_9, ElementsAreArray_vector_u16, ElementsAreArray_vector_u8,
    MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u16,
    MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8,
    MakePredicateFormatterFromMatcher_EqMatcher_const_i8_ptr, MakePredicateFormatterFromMatcher_EqMatcher_string,
    MakePredicateFormatterFromMatcher_EqMatcher_u32, MakePredicateFormatterFromMatcher_FloatingEqMatcher_f64,
    MakePredicateFormatterFromMatcher_Matcher_Status, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u16,
    PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8, PredicateFormatterFromMatcher_EqMatcher_const_i8_ptr,
    PredicateFormatterFromMatcher_EqMatcher_string, PredicateFormatterFromMatcher_EqMatcher_u32,
    PredicateFormatterFromMatcher_FloatingEqMatcher_f64, PredicateFormatterFromMatcher_Matcher_Status,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Eq_const_i8_ptr, Eq_u32, Matcher_Status,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GenerateNames_ca07, TypeParameterizedTest_2698,
};
use crate::test_::unittests::copies::third_party::inspector_protocol::crdtp::span::SpanFrom_vector_u16_void;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::DoubleEq;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{EqMatcher_string, Eq_string};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_Test, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};
use crate::third_party::inspector_protocol::crdtp::cbor::{
    AppendString8EntryToCBORMap, CBORTokenizer, CheckCBORMessage, EncodeBinary, EncodeDouble, EncodeFalse,
    EncodeFromLatin1, EncodeFromUTF16, EncodeIndefiniteLengthArrayStart, EncodeIndefiniteLengthMapStart, EncodeInt32,
    EncodeNull, EncodeStop, EncodeString16, EncodeString8, EncodeTrue, EnvelopeEncoder, EnvelopeHeader,
    GetString8ValueFromMap, HasKeyInMap, IsCBORMessage, NewCBOREncoder, ParseCBOR, WriteTokenStart, cbor_token_tag,
    major_type,
};
use crate::third_party::inspector_protocol::crdtp::json::{NewJSONEncoder, ParseJSON};
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler_vtable;
use crate::third_party::inspector_protocol::crdtp::span::{SpanFrom, SpanFrom_string_ref, SpanFrom_vector_u8_void};
use crate::third_party::inspector_protocol::crdtp::status::{Status, StatusOr_EnvelopeHeader, error};
use crate::third_party::inspector_protocol::crdtp::status_test_support::{StatusIs, StatusIsOk};
use crate::third_party::inspector_protocol::crdtp::test_platform_v8::UTF16ToUTF8;
use crate::third_party::libc__::src::src::string::{to_string_f64, to_string_i32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCBORMessage_SomeSmokeTests_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCBORMessage_SomeSmokeTests_Test_vtable {
    pub destroy: unsafe fn(*mut IsCBORMessage_SomeSmokeTests_Test),
    pub delete: unsafe fn(*mut IsCBORMessage_SomeSmokeTests_Test),
    pub SetUp: unsafe fn(*mut IsCBORMessage_SomeSmokeTests_Test),
    pub TearDown: unsafe fn(*mut IsCBORMessage_SomeSmokeTests_Test),
    pub TestBody: unsafe fn(*mut IsCBORMessage_SomeSmokeTests_Test),
    pub Setup: unsafe fn(*mut IsCBORMessage_SomeSmokeTests_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IsCBORMessage_SomeSmokeTests_Test_VTABLE: rt::Const<
    (rt::VTable<IsCBORMessage_SomeSmokeTests_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsCBORMessage_SomeSmokeTests_Test_vtable {
        destroy: IsCBORMessage_SomeSmokeTests_Test::dtor,
        delete: |p0| unsafe {
            IsCBORMessage_SomeSmokeTests_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IsCBORMessage_SomeSmokeTests_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IsCBORMessage_SomeSmokeTests_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const IsCBORMessage_SomeSmokeTests_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut empty = vector_u8::new();
        let _empty = rt::guard(&raw mut empty);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsCBORMessage(SpanFrom_vector_u8_void(&raw const empty))),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        34,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCBORMessage(SpanFrom(empty))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut hello = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut hello,
            initializer_list_u8 {
                __begin_: &[b'H', b'e', b'l', b'o', b' ', b't', b'h', b'e', b'r', b'e', b'!'] as *const [u8; 11]
                    as *const u8,
                __size_: 11,
            },
        );
        let _hello = rt::guard(&raw mut hello);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsCBORMessage(SpanFrom_vector_u8_void(&raw const hello))),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        37,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCBORMessage(SpanFrom(hello))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let mut example = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut example,
            initializer_list_u8 { __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 0] as *const [u8; 6] as *const u8, __size_: 6 },
        );
        let _example = rt::guard(&raw mut example);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsCBORMessage(SpanFrom_vector_u8_void(
                    &raw const example,
                ))),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        39,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCBORMessage(SpanFrom(example))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        let mut one = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut one,
            initializer_list_u8 { __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 1, 1] as *const [u8; 7] as *const u8, __size_: 7 },
        );
        let _one = rt::guard(&raw mut one);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsCBORMessage(SpanFrom_vector_u8_void(&raw const one))),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        41,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCBORMessage(SpanFrom(one))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static IsCBORMessage_SomeSmokeTests_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IsCBORMessage_SomeSmokeTests_Test_test_info_() {
    *IsCBORMessage_SomeSmokeTests_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c48d);
        string::ctor_0(t_1.p(), c"IsCBORMessage".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SomeSmokeTests".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                32,
            ),
            unique_ptr_c48d::release({
                *t_4.p() = __Cr_make_unique_5c2c_712_b5c2c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IsCBORMessage_SomeSmokeTests_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessage_SmallestValidExample_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessage_SmallestValidExample_Test_vtable {
    pub destroy: unsafe fn(*mut CheckCBORMessage_SmallestValidExample_Test),
    pub delete: unsafe fn(*mut CheckCBORMessage_SmallestValidExample_Test),
    pub SetUp: unsafe fn(*mut CheckCBORMessage_SmallestValidExample_Test),
    pub TearDown: unsafe fn(*mut CheckCBORMessage_SmallestValidExample_Test),
    pub TestBody: unsafe fn(*mut CheckCBORMessage_SmallestValidExample_Test),
    pub Setup: unsafe fn(*mut CheckCBORMessage_SmallestValidExample_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CheckCBORMessage_SmallestValidExample_Test_VTABLE: rt::Const<(
    rt::VTable<CheckCBORMessage_SmallestValidExample_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CheckCBORMessage_SmallestValidExample_Test_vtable {
        destroy: CheckCBORMessage_SmallestValidExample_Test::dtor,
        delete: |p0| unsafe {
            CheckCBORMessage_SmallestValidExample_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CheckCBORMessage_SmallestValidExample_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CheckCBORMessage_SmallestValidExample_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const CheckCBORMessage_SmallestValidExample_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The smallest example that we consider valid for this lightweight check is
        // an empty dictionary inside of an envelope.
        let mut empty_dict = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut empty_dict,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 2, EncodeIndefiniteLengthMapStart(), EncodeStop()] as *const [u8; 8]
                    as *const u8,
                __size_: 8,
            },
        );
        let _empty_dict = rt::guard(&raw mut empty_dict);
        let status = CheckCBORMessage(SpanFrom_vector_u8_void(&raw const empty_dict));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static CheckCBORMessage_SmallestValidExample_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CheckCBORMessage_SmallestValidExample_Test_test_info_() {
    *CheckCBORMessage_SmallestValidExample_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a1b);
        string::ctor_0(t_1.p(), c"CheckCBORMessage".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallestValidExample".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                44,
            ),
            unique_ptr_3a1b::release({
                *t_4.p() = make_unique_51bb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckCBORMessage_SmallestValidExample_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessage_ValidCBORButNotValidMessage_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessage_ValidCBORButNotValidMessage_Test_vtable {
    pub destroy: unsafe fn(*mut CheckCBORMessage_ValidCBORButNotValidMessage_Test),
    pub delete: unsafe fn(*mut CheckCBORMessage_ValidCBORButNotValidMessage_Test),
    pub SetUp: unsafe fn(*mut CheckCBORMessage_ValidCBORButNotValidMessage_Test),
    pub TearDown: unsafe fn(*mut CheckCBORMessage_ValidCBORButNotValidMessage_Test),
    pub TestBody: unsafe fn(*mut CheckCBORMessage_ValidCBORButNotValidMessage_Test),
    pub Setup:
        unsafe fn(*mut CheckCBORMessage_ValidCBORButNotValidMessage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CheckCBORMessage_ValidCBORButNotValidMessage_Test_VTABLE: rt::Const<(
    rt::VTable<CheckCBORMessage_ValidCBORButNotValidMessage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CheckCBORMessage_ValidCBORButNotValidMessage_Test_vtable {
        destroy: CheckCBORMessage_ValidCBORButNotValidMessage_Test::dtor,
        delete: |p0| unsafe {
            CheckCBORMessage_ValidCBORButNotValidMessage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CheckCBORMessage_ValidCBORButNotValidMessage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CheckCBORMessage_ValidCBORButNotValidMessage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const CheckCBORMessage_ValidCBORButNotValidMessage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The CBOR parser supports parsing values that aren't messages. E.g., this is
        // the encoded unsigned int 7 (CBOR really encodes it as a single byte with
        // value 7).
        let mut not_a_message = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut not_a_message,
            initializer_list_u8 { __begin_: &[7u8] as *const [u8; 1] as *const u8, __size_: 1 },
        );
        let _not_a_message = rt::guard(&raw mut not_a_message);
        // Show that the parser (happily) decodes it into JSON
        let mut json = rt::room!(string);
        string::ctor(&raw mut json);
        let _json = rt::guard(&raw mut json);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut json, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(SpanFrom_vector_u8_void(&raw const not_a_message), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_636fd(
                &raw mut gtest_ar,
                c"\"7\"".as_ptr(),
                c"json".as_ptr(),
                c"7".as_ptr() as *const [i8; 2],
                &raw const json,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher_Status);
                rt::temp!(t_9, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_9.p(), {
                    StatusIs(t_10.p(), error::CBOR_INVALID_START_BYTE, 0);
                    t_10.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_9.live(),
                    c"CheckCBORMessage(SpanFrom(not_a_message))".as_ptr(),
                    &CheckCBORMessage(SpanFrom_vector_u8_void(&raw const not_a_message)),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static CheckCBORMessage_ValidCBORButNotValidMessage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CheckCBORMessage_ValidCBORButNotValidMessage_Test_test_info_() {
    *CheckCBORMessage_ValidCBORButNotValidMessage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4f39);
        string::ctor_0(t_1.p(), c"CheckCBORMessage".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ValidCBORButNotValidMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    53,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                53,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                53,
            ),
            unique_ptr_4f39::release({
                *t_4.p() = make_unique_c497();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckCBORMessage_ValidCBORButNotValidMessage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessage_EmptyMessage_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessage_EmptyMessage_Test_vtable {
    pub destroy: unsafe fn(*mut CheckCBORMessage_EmptyMessage_Test),
    pub delete: unsafe fn(*mut CheckCBORMessage_EmptyMessage_Test),
    pub SetUp: unsafe fn(*mut CheckCBORMessage_EmptyMessage_Test),
    pub TearDown: unsafe fn(*mut CheckCBORMessage_EmptyMessage_Test),
    pub TestBody: unsafe fn(*mut CheckCBORMessage_EmptyMessage_Test),
    pub Setup: unsafe fn(*mut CheckCBORMessage_EmptyMessage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CheckCBORMessage_EmptyMessage_Test_VTABLE: rt::Const<(
    rt::VTable<CheckCBORMessage_EmptyMessage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CheckCBORMessage_EmptyMessage_Test_vtable {
        destroy: CheckCBORMessage_EmptyMessage_Test::dtor,
        delete: |p0| unsafe {
            CheckCBORMessage_EmptyMessage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CheckCBORMessage_EmptyMessage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CheckCBORMessage_EmptyMessage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const CheckCBORMessage_EmptyMessage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut empty = vector_u8::new();
        let _empty = rt::guard(&raw mut empty);
        let status = CheckCBORMessage(SpanFrom_vector_u8_void(&raw const empty));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 0);
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static CheckCBORMessage_EmptyMessage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CheckCBORMessage_EmptyMessage_Test_test_info_() {
    *CheckCBORMessage_EmptyMessage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_77f7);
        string::ctor_0(t_1.p(), c"CheckCBORMessage".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                73,
            ),
            unique_ptr_77f7::release({
                *t_4.p() = make_unique_7b31();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckCBORMessage_EmptyMessage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessage_InvalidStartByte_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessage_InvalidStartByte_Test_vtable {
    pub destroy: unsafe fn(*mut CheckCBORMessage_InvalidStartByte_Test),
    pub delete: unsafe fn(*mut CheckCBORMessage_InvalidStartByte_Test),
    pub SetUp: unsafe fn(*mut CheckCBORMessage_InvalidStartByte_Test),
    pub TearDown: unsafe fn(*mut CheckCBORMessage_InvalidStartByte_Test),
    pub TestBody: unsafe fn(*mut CheckCBORMessage_InvalidStartByte_Test),
    pub Setup: unsafe fn(*mut CheckCBORMessage_InvalidStartByte_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CheckCBORMessage_InvalidStartByte_Test_VTABLE: rt::Const<(
    rt::VTable<CheckCBORMessage_InvalidStartByte_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CheckCBORMessage_InvalidStartByte_Test_vtable {
        destroy: CheckCBORMessage_InvalidStartByte_Test::dtor,
        delete: |p0| unsafe {
            CheckCBORMessage_InvalidStartByte_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CheckCBORMessage_InvalidStartByte_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CheckCBORMessage_InvalidStartByte_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const CheckCBORMessage_InvalidStartByte_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Here we test that some actual json, which usually starts with {, is not
        // considered CBOR. CBOR messages must start with 0xd8, 0x5a, the envelope
        // start bytes.
        let status = CheckCBORMessage(SpanFrom(c"{\"msg\": \"Hello, world.\"}".as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::CBOR_INVALID_START_BYTE, 0);
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static CheckCBORMessage_InvalidStartByte_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CheckCBORMessage_InvalidStartByte_Test_test_info_() {
    *CheckCBORMessage_InvalidStartByte_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_22e4_022e4);
        string::ctor_0(t_1.p(), c"CheckCBORMessage".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidStartByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                79,
            ),
            __Cr_unique_ptr_22e4_022e4::release({
                *t_4.p() = make_unique_6eff();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckCBORMessage_InvalidStartByte_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessage_InvalidEnvelopes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessage_InvalidEnvelopes_Test_vtable {
    pub destroy: unsafe fn(*mut CheckCBORMessage_InvalidEnvelopes_Test),
    pub delete: unsafe fn(*mut CheckCBORMessage_InvalidEnvelopes_Test),
    pub SetUp: unsafe fn(*mut CheckCBORMessage_InvalidEnvelopes_Test),
    pub TearDown: unsafe fn(*mut CheckCBORMessage_InvalidEnvelopes_Test),
    pub TestBody: unsafe fn(*mut CheckCBORMessage_InvalidEnvelopes_Test),
    pub Setup: unsafe fn(*mut CheckCBORMessage_InvalidEnvelopes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CheckCBORMessage_InvalidEnvelopes_Test_VTABLE: rt::Const<(
    rt::VTable<CheckCBORMessage_InvalidEnvelopes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CheckCBORMessage_InvalidEnvelopes_Test_vtable {
        destroy: CheckCBORMessage_InvalidEnvelopes_Test::dtor,
        delete: |p0| unsafe {
            CheckCBORMessage_InvalidEnvelopes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CheckCBORMessage_InvalidEnvelopes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CheckCBORMessage_InvalidEnvelopes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const CheckCBORMessage_InvalidEnvelopes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 { __begin_: &[0xd8u8, 0x5a] as *const [u8; 2] as *const u8, __size_: 2 },
        );
        let _bytes = rt::guard(&raw mut bytes);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 2);
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"CheckCBORMessage(SpanFrom(bytes))".as_ptr(),
                    &CheckCBORMessage(SpanFrom_vector_u8_void(&raw const bytes)),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        vector_u8::op_assign_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 { __begin_: &[0xd8u8, 0x5a, 0] as *const [u8; 3] as *const u8, __size_: 3 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher_Status);
                rt::temp!(t_6, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_6.p(), {
                    StatusIs(t_7.p(), error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 3);
                    t_7.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_6.live(),
                    c"CheckCBORMessage(SpanFrom(bytes))".as_ptr(),
                    &CheckCBORMessage(SpanFrom_vector_u8_void(&raw const bytes)),
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        vector_u8::op_assign_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 { __begin_: &[0xd8u8, 0x5a, 0, 0] as *const [u8; 4] as *const u8, __size_: 4 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_12, Matcher_Status);
                rt::temp!(t_11, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_11.p(), {
                    StatusIs(t_12.p(), error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 4);
                    t_12.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_11.live(),
                    c"CheckCBORMessage(SpanFrom(bytes))".as_ptr(),
                    &CheckCBORMessage(SpanFrom_vector_u8_void(&raw const bytes)),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        vector_u8::op_assign_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 { __begin_: &[0xd8u8, 0x5a, 0, 0, 0] as *const [u8; 5] as *const u8, __size_: 5 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, Matcher_Status);
                rt::temp!(t_16, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_16.p(), {
                    StatusIs(t_17.p(), error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 5);
                    t_17.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_16.live(),
                    c"CheckCBORMessage(SpanFrom(bytes))".as_ptr(),
                    &CheckCBORMessage(SpanFrom_vector_u8_void(&raw const bytes)),
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        vector_u8::op_assign_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 { __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 0] as *const [u8; 6] as *const u8, __size_: 6 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, Matcher_Status);
                rt::temp!(t_21, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_21.p(), {
                    StatusIs(t_22.p(), error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE, 6);
                    t_22.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_21.live(),
                    c"CheckCBORMessage(SpanFrom(bytes))".as_ptr(),
                    &CheckCBORMessage(SpanFrom_vector_u8_void(&raw const bytes)),
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
    }
}

pub static CheckCBORMessage_InvalidEnvelopes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CheckCBORMessage_InvalidEnvelopes_Test_test_info_() {
    *CheckCBORMessage_InvalidEnvelopes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_19fe);
        string::ctor_0(t_1.p(), c"CheckCBORMessage".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidEnvelopes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    87,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                87,
            ),
            unique_ptr_19fe::release({
                *t_4.p() = make_unique_2644();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckCBORMessage_InvalidEnvelopes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessage_MapStartExpected_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessage_MapStartExpected_Test_vtable {
    pub destroy: unsafe fn(*mut CheckCBORMessage_MapStartExpected_Test),
    pub delete: unsafe fn(*mut CheckCBORMessage_MapStartExpected_Test),
    pub SetUp: unsafe fn(*mut CheckCBORMessage_MapStartExpected_Test),
    pub TearDown: unsafe fn(*mut CheckCBORMessage_MapStartExpected_Test),
    pub TestBody: unsafe fn(*mut CheckCBORMessage_MapStartExpected_Test),
    pub Setup: unsafe fn(*mut CheckCBORMessage_MapStartExpected_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CheckCBORMessage_MapStartExpected_Test_VTABLE: rt::Const<(
    rt::VTable<CheckCBORMessage_MapStartExpected_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CheckCBORMessage_MapStartExpected_Test_vtable {
        destroy: CheckCBORMessage_MapStartExpected_Test::dtor,
        delete: |p0| unsafe {
            CheckCBORMessage_MapStartExpected_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CheckCBORMessage_MapStartExpected_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CheckCBORMessage_MapStartExpected_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const CheckCBORMessage_MapStartExpected_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 { __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 1] as *const [u8; 6] as *const u8, __size_: 6 },
        );
        let _bytes = rt::guard(&raw mut bytes);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, 6);
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"CheckCBORMessage(SpanFrom(bytes))".as_ptr(),
                    &CheckCBORMessage(SpanFrom_vector_u8_void(&raw const bytes)),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static CheckCBORMessage_MapStartExpected_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CheckCBORMessage_MapStartExpected_Test_test_info_() {
    *CheckCBORMessage_MapStartExpected_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e778);
        string::ctor_0(t_1.p(), c"CheckCBORMessage".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MapStartExpected".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                105,
            ),
            unique_ptr_e778::release({
                *t_4.p() = make_unique_9149();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckCBORMessage_MapStartExpected_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_Roundtrips23_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_Roundtrips23_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32Test_Roundtrips23_Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32Test_Roundtrips23_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeInt32Test_Roundtrips23_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeInt32Test_Roundtrips23_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeInt32Test_Roundtrips23_Test),
    pub Setup: unsafe fn(*mut EncodeDecodeInt32Test_Roundtrips23_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeInt32Test_Roundtrips23_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32Test_Roundtrips23_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32Test_Roundtrips23_Test_vtable {
        destroy: EncodeDecodeInt32Test_Roundtrips23_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeInt32Test_Roundtrips23_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeInt32Test_Roundtrips23_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeInt32Test_Roundtrips23_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const EncodeDecodeInt32Test_Roundtrips23_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This roundtrips the int32_t value 23 through the pair of EncodeInt32 /
        // CBORTokenizer; this is interesting since 23 is encoded as a single byte.
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeInt32(23, &raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_3 = rt::room!(array_u8_1);
                rt::temp!(t_2, ElementsAreArrayMatcher_u8);
                rt::temp!(t_1, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_1.p(), {
                    ElementsAreArray_array_u8_1(t_2.p(), {
                        t_3 = array_u8_1 { __elems_: [23] };
                        &raw const t_3
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"encoded".as_ptr(),
                    &raw const encoded,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::INT32".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::INT32,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"23".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &23,
                &CBORTokenizer::GetInt32(&raw const tokenizer),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DONE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static EncodeDecodeInt32Test_Roundtrips23_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeInt32Test_Roundtrips23_Test_test_info_() {
    *EncodeDecodeInt32Test_Roundtrips23_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_06f9);
        string::ctor_0(t_1.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Roundtrips23".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    119,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                119,
            ),
            unique_ptr_06f9::release({
                *t_4.p() = make_unique_26c6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32Test_Roundtrips23_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_RoundtripsUint8_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_RoundtripsUint8_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsUint8_Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsUint8_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsUint8_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsUint8_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsUint8_Test),
    pub Setup: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsUint8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeInt32Test_RoundtripsUint8_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32Test_RoundtripsUint8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32Test_RoundtripsUint8_Test_vtable {
        destroy: EncodeDecodeInt32Test_RoundtripsUint8_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeInt32Test_RoundtripsUint8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeInt32Test_RoundtripsUint8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeInt32Test_RoundtripsUint8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const EncodeDecodeInt32Test_RoundtripsUint8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This roundtrips the int32_t value 42 through the pair of EncodeInt32 /
        // CBORTokenizer. This is different from Roundtrip23 because 42 is encoded
        // in an extra byte after the initial one.
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeInt32(42, &raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_3 = rt::room!(array_u8_2);
                rt::temp!(t_2, ElementsAreArrayMatcher_u8);
                rt::temp!(t_1, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_1.p(), {
                    ElementsAreArray_array_u8_2(t_2.p(), {
                        t_3 = array_u8_2 { __elems_: [24, 42] };
                        &raw const t_3
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"encoded".as_ptr(),
                    &raw const encoded,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::INT32".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::INT32,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &42,
                &CBORTokenizer::GetInt32(&raw const tokenizer),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DONE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static EncodeDecodeInt32Test_RoundtripsUint8_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeInt32Test_RoundtripsUint8_Test_test_info_() {
    *EncodeDecodeInt32Test_RoundtripsUint8_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e26);
        string::ctor_0(t_1.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RoundtripsUint8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    136,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                136,
            ),
            unique_ptr_5e26::release({
                *t_4.p() = make_unique_cc50();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32Test_RoundtripsUint8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_RoundtripsUint16_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_RoundtripsUint16_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsUint16_Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsUint16_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsUint16_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsUint16_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsUint16_Test),
    pub Setup: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsUint16_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeInt32Test_RoundtripsUint16_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32Test_RoundtripsUint16_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32Test_RoundtripsUint16_Test_vtable {
        destroy: EncodeDecodeInt32Test_RoundtripsUint16_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeInt32Test_RoundtripsUint16_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeInt32Test_RoundtripsUint16_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeInt32Test_RoundtripsUint16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const EncodeDecodeInt32Test_RoundtripsUint16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // 500 is encoded as a uint16 after the initial byte.
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeInt32(500, &raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"encoded.size()".as_ptr(),
                &3,
                &vector_u8::size(&raw const encoded),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"25".as_ptr(),
                c"encoded[0]".as_ptr(),
                &25,
                vector_u8::op_index(&raw mut encoded, 0),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0x01".as_ptr(),
                c"encoded[1]".as_ptr(),
                &1,
                vector_u8::op_index(&raw mut encoded, 1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0xf4".as_ptr(),
                c"encoded[2]".as_ptr(),
                &0xf4,
                vector_u8::op_index(&raw mut encoded, 2),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::INT32".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::INT32,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"500".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &500,
                &CBORTokenizer::GetInt32(&raw const tokenizer),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DONE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static EncodeDecodeInt32Test_RoundtripsUint16_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeInt32Test_RoundtripsUint16_Test_test_info_() {
    *EncodeDecodeInt32Test_RoundtripsUint16_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eb7d);
        string::ctor_0(t_1.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RoundtripsUint16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    154,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                154,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                154,
            ),
            unique_ptr_eb7d::release({
                *t_4.p() = make_unique_323d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32Test_RoundtripsUint16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_RoundtripsInt32Max_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_RoundtripsInt32Max_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsInt32Max_Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsInt32Max_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsInt32Max_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsInt32Max_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsInt32Max_Test),
    pub Setup: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsInt32Max_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeInt32Test_RoundtripsInt32Max_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32Test_RoundtripsInt32Max_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32Test_RoundtripsInt32Max_Test_vtable {
        destroy: EncodeDecodeInt32Test_RoundtripsInt32Max_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeInt32Test_RoundtripsInt32Max_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeInt32Test_RoundtripsInt32Max_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeInt32Test_RoundtripsInt32Max_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeDecodeInt32Test_RoundtripsInt32Max_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // std::numeric_limits<int32_t> is encoded as a uint32 after the initial byte.
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeInt32(i32::MAX, &raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_3 = rt::room!(array_u8_5);
                rt::temp!(t_2, ElementsAreArrayMatcher_u8);
                rt::temp!(t_1, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_1.p(), {
                    ElementsAreArray_array_u8_5(t_2.p(), {
                        t_3 = array_u8_5 { __elems_: [26, 0x7f, 0xff, 0xff, 0xff] };
                        &raw const t_3
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"encoded".as_ptr(),
                    &raw const encoded,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::INT32".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::INT32,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::max()".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &i32::MAX,
                &CBORTokenizer::GetInt32(&raw const tokenizer),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DONE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static EncodeDecodeInt32Test_RoundtripsInt32Max_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeInt32Test_RoundtripsInt32Max_Test_test_info_() {
    *EncodeDecodeInt32Test_RoundtripsInt32Max_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd69);
        string::ctor_0(t_1.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RoundtripsInt32Max".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                174,
            ),
            unique_ptr_fd69::release({
                *t_4.p() = make_unique_5cfb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32Test_RoundtripsInt32Max_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_RoundtripsInt32Min_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_RoundtripsInt32Min_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsInt32Min_Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsInt32Min_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsInt32Min_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsInt32Min_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsInt32Min_Test),
    pub Setup: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsInt32Min_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeInt32Test_RoundtripsInt32Min_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32Test_RoundtripsInt32Min_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32Test_RoundtripsInt32Min_Test_vtable {
        destroy: EncodeDecodeInt32Test_RoundtripsInt32Min_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeInt32Test_RoundtripsInt32Min_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeInt32Test_RoundtripsInt32Min_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeInt32Test_RoundtripsInt32Min_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeDecodeInt32Test_RoundtripsInt32Min_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // std::numeric_limits<int32_t> is encoded as a uint32 (4 unsigned bytes)
        // after the initial byte, which effectively carries the sign by
        // designating the token as NEGATIVE.
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeInt32(i32::MIN, &raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_3 = rt::room!(array_u8_5);
                rt::temp!(t_2, ElementsAreArrayMatcher_u8);
                rt::temp!(t_1, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_1.p(), {
                    ElementsAreArray_array_u8_5(t_2.p(), {
                        t_3 = array_u8_5 { __elems_: [(1 << 5) | 26, 0x7f, 0xff, 0xff, 0xff] };
                        &raw const t_3
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"encoded".as_ptr(),
                    &raw const encoded,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::INT32".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::INT32,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::min()".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &i32::MIN,
                &CBORTokenizer::GetInt32(&raw const tokenizer),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // It's nice to see how the min int32 value reads in hex:
        // That is, -1 minus the unsigned payload (0x7fffffff, see above).
        let expected: i32 = (-1i32).wrapping_sub(0x7fffffff);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &raw const expected,
                &CBORTokenizer::GetInt32(&raw const tokenizer),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DONE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static EncodeDecodeInt32Test_RoundtripsInt32Min_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeInt32Test_RoundtripsInt32Min_Test_test_info_() {
    *EncodeDecodeInt32Test_RoundtripsInt32Min_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f0db);
        string::ctor_0(t_1.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RoundtripsInt32Min".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                193,
            ),
            unique_ptr_f0db::release({
                *t_4.p() = make_unique_2887();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32Test_RoundtripsInt32Min_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_CantRoundtripUint32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_CantRoundtripUint32_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32Test_CantRoundtripUint32_Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32Test_CantRoundtripUint32_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeInt32Test_CantRoundtripUint32_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeInt32Test_CantRoundtripUint32_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeInt32Test_CantRoundtripUint32_Test),
    pub Setup:
        unsafe fn(*mut EncodeDecodeInt32Test_CantRoundtripUint32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeInt32Test_CantRoundtripUint32_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32Test_CantRoundtripUint32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32Test_CantRoundtripUint32_Test_vtable {
        destroy: EncodeDecodeInt32Test_CantRoundtripUint32_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeInt32Test_CantRoundtripUint32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeInt32Test_CantRoundtripUint32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeInt32Test_CantRoundtripUint32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeDecodeInt32Test_CantRoundtripUint32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // 0xdeadbeef is a value which does not fit below
        // std::numerical_limits<int32_t>::max(), so we can't encode
        // it with EncodeInt32. However, CBOR does support this, so we
        // encode it here manually with the internal routine, just to observe
        // that it's considered an invalid int32 by CBORTokenizer.
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        WriteTokenStart(major_type::UNSIGNED, 0xdeadbeef, &raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_3 = rt::room!(array_u8_5);
                rt::temp!(t_2, ElementsAreArrayMatcher_u8);
                rt::temp!(t_1, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_1.p(), {
                    ElementsAreArray_array_u8_5(t_2.p(), {
                        t_3 = array_u8_5 { __elems_: [26, 0xde, 0xad, 0xbe, 0xef] };
                        &raw const t_3
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"encoded".as_ptr(),
                    &raw const encoded,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Now try to decode; we treat this as an invalid INT32.
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::ERROR_VALUE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::ERROR_VALUE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_11, Matcher_Status);
                rt::temp!(t_10, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_10.p(), {
                    StatusIs(t_11.p(), error::CBOR_INVALID_INT32, 0);
                    t_11.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_10.live(),
                    c"tokenizer.Status()".as_ptr(),
                    &CBORTokenizer::Status(&raw const tokenizer),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static EncodeDecodeInt32Test_CantRoundtripUint32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeInt32Test_CantRoundtripUint32_Test_test_info_() {
    *EncodeDecodeInt32Test_CantRoundtripUint32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2597);
        string::ctor_0(t_1.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CantRoundtripUint32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                217,
            ),
            unique_ptr_2597::release({
                *t_4.p() = make_unique_0741();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32Test_CantRoundtripUint32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_DecodeErrorCases_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_DecodeErrorCases_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32Test_DecodeErrorCases_Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32Test_DecodeErrorCases_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeInt32Test_DecodeErrorCases_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeInt32Test_DecodeErrorCases_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeInt32Test_DecodeErrorCases_Test),
    pub Setup: unsafe fn(*mut EncodeDecodeInt32Test_DecodeErrorCases_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeInt32Test_DecodeErrorCases_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32Test_DecodeErrorCases_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32Test_DecodeErrorCases_Test_vtable {
        destroy: EncodeDecodeInt32Test_DecodeErrorCases_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeInt32Test_DecodeErrorCases_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeInt32Test_DecodeErrorCases_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeInt32Test_DecodeErrorCases_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const EncodeDecodeInt32Test_DecodeErrorCases_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut tests = rt::room!(__Cr_vector_TestCase_af2b2);
        {
            rt::large_temp!(t_1, [EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase; 6]);
            let a_2 = t_1.p() as *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase;
            let t_8: [u8; 1] = [24];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*a_2).data,
                initializer_list_u8 { __begin_: &raw const t_8 as *const u8, __size_: 1 },
            );
            string::ctor_0(
                &raw mut (*a_2).msg,
                c"additional info = 24 would require 1 byte of payload (but it's 0)".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            let v_3 = a_2.add(1);
            let t_9: [u8; 4] = [27, 0xaa, 0xbb, 0xcc];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*v_3).data,
                initializer_list_u8 { __begin_: &raw const t_9 as *const u8, __size_: 4 },
            );
            string::ctor_0(
                &raw mut (*v_3).msg,
                c"additional info = 27 would require 8 bytes of payload (but it's 3)".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            let v_4 = a_2.add(2);
            let t_10: [u8; 1] = [29];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*v_4).data,
                initializer_list_u8 { __begin_: &raw const t_10 as *const u8, __size_: 1 },
            );
            string::ctor_0(
                &raw mut (*v_4).msg,
                c"additional info = 29 isn't recognized".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            let v_5 = a_2.add(3);
            let t_11: [u8; 9] = [(1 << 5) | 27, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*v_5).data,
                initializer_list_u8 { __begin_: &raw const t_11 as *const u8, __size_: 9 },
            );
            string::ctor_0(
                &raw mut (*v_5).msg,
                c"Max UINT64 payload is outside the allowed range".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            let v_6 = a_2.add(4);
            let t_12: [u8; 5] = [(1 << 5) | 26, 0xff, 0xff, 0xff, 0xff];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*v_6).data,
                initializer_list_u8 { __begin_: &raw const t_12 as *const u8, __size_: 5 },
            );
            string::ctor_0(
                &raw mut (*v_6).msg,
                c"Max UINT32 payload is outside the allowed range".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            let v_7 = a_2.add(5);
            let t_13: [u8; 5] = [(1 << 5) | 26, 0x80, 0, 0, 0];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*v_7).data,
                initializer_list_u8 { __begin_: &raw const t_13 as *const u8, __size_: 5 },
            );
            string::ctor_0(
                &raw mut (*v_7).msg,
                c"UINT32 payload w/ high bit set is outside the allowed range".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            __Cr_vector_TestCase_af2b2::ctor(
                &raw mut tests,
                std__initializer_list_TestCase_027be {
                    __begin_: t_1.live() as *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
                    __size_: 6,
                },
            );
        }
        let _tests = rt::guard(&raw mut tests);
        for test in rt::each(
            __Cr_vector_TestCase_af2b2::begin(&raw mut tests).__i_,
            __Cr_vector_TestCase_af2b2::end(&raw mut tests).__i_,
        ) {
            let mut gtest_trace_260 = rt::room!(ScopedTrace);
            ScopedTrace::ctor_string_ref(
                &raw mut gtest_trace_260,
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                260,
                &raw const (*test).msg,
            );
            let _gtest_trace_260 = rt::guard(&raw mut gtest_trace_260);
            let mut tokenizer = rt::room!(CBORTokenizer);
            CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const (*test).data));
            let _tokenizer = rt::guard(&raw mut tokenizer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::ERROR_VALUE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &cbor_token_tag::ERROR_VALUE,
                    &CBORTokenizer::TokenTag(&raw const tokenizer),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_14, Message);
                        rt::temp!(t_16, AssertHelper);
                        Message::ctor(t_14.p());
                        let a_15 = t_14.live() as *const Message;
                        AssertHelper::ctor(
                            t_16.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            262,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_18, Matcher_Status);
                    rt::temp!(t_17, PredicateFormatterFromMatcher_Matcher_Status);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_17.p(), {
                        StatusIs(t_18.p(), error::CBOR_INVALID_INT32, 0);
                        t_18.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                        &raw mut gtest_ar,
                        t_17.live(),
                        c"tokenizer.Status()".as_ptr(),
                        &CBORTokenizer::Status(&raw const tokenizer),
                    );
                }
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            263,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
    }
}

pub static EncodeDecodeInt32Test_DecodeErrorCases_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeInt32Test_DecodeErrorCases_Test_test_info_() {
    *EncodeDecodeInt32Test_DecodeErrorCases_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f541);
        string::ctor_0(t_1.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DecodeErrorCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                239,
            ),
            unique_ptr_f541::release({
                *t_4.p() = make_unique_ae11();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32Test_DecodeErrorCases_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    pub data: vector_u8,
    pub msg: string,
}

impl rt::Destroy for EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase) {
        EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase::dtor(this)
    }
}

impl EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_u8::ctor_vector_u8_ref(&raw mut (*this).data, &raw const (*p1).data);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).msg, &raw const (*p1).msg);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).msg);
        vector_u8::dtor(&raw mut (*this).data);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_RoundtripsMinus24_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_RoundtripsMinus24_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsMinus24_Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsMinus24_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsMinus24_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsMinus24_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsMinus24_Test),
    pub Setup: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsMinus24_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeInt32Test_RoundtripsMinus24_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32Test_RoundtripsMinus24_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32Test_RoundtripsMinus24_Test_vtable {
        destroy: EncodeDecodeInt32Test_RoundtripsMinus24_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeInt32Test_RoundtripsMinus24_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeInt32Test_RoundtripsMinus24_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeInt32Test_RoundtripsMinus24_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeDecodeInt32Test_RoundtripsMinus24_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This roundtrips the int32_t value -24 through the pair of EncodeInt32 /
        // CBORTokenizer; this is interesting since -24 is encoded as
        // a single byte as NEGATIVE, and it tests the specific encoding
        // (note how for unsigned the single byte covers values up to 23).
        // Additional examples are covered in RoundtripsAdditionalExamples.
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeInt32(-24, &raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_3 = rt::room!(array_u8_1);
                rt::temp!(t_2, ElementsAreArrayMatcher_u8);
                rt::temp!(t_1, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_1.p(), {
                    ElementsAreArray_array_u8_1(t_2.p(), {
                        t_3 = array_u8_1 { __elems_: [(1 << 5) | 23] };
                        &raw const t_3
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"encoded".as_ptr(),
                    &raw const encoded,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        277,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::INT32".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::INT32,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-24".as_ptr(),
                c"tokenizer.GetInt32()".as_ptr(),
                &-24,
                &CBORTokenizer::GetInt32(&raw const tokenizer),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        282,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DONE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        284,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static EncodeDecodeInt32Test_RoundtripsMinus24_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeInt32Test_RoundtripsMinus24_Test_test_info_() {
    *EncodeDecodeInt32Test_RoundtripsMinus24_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b8dd);
        string::ctor_0(t_1.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RoundtripsMinus24".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                267,
            ),
            unique_ptr_b8dd::release({
                *t_4.p() = make_unique_a697();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32Test_RoundtripsMinus24_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test),
    pub Setup: unsafe fn(
        *mut EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test_vtable {
        destroy: EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut examples = rt::room!(vector_i32);
        vector_i32::ctor_initializer_list_i32(
            &raw mut examples,
            initializer_list_i32 {
                __begin_: &[
                    -1i32,
                    -10,
                    -24,
                    -25,
                    -300,
                    -30000,
                    -300 * 1000,
                    -1000 * 1000,
                    -1000 * 1000 * 1000,
                    i32::MIN,
                ] as *const [i32; 10] as *const i32,
                __size_: 10,
            },
        );
        let _examples = rt::guard(&raw mut examples);
        for example in rt::values(vector_i32::begin(&raw mut examples).__i_, vector_i32::end(&raw mut examples).__i_) {
            let mut gtest_trace_299 = rt::room!(ScopedTrace);
            {
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_1, string);
                ScopedTrace::ctor_string_ref(
                    &raw mut gtest_trace_299,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                    299,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                            t_1.p(),
                            {
                                string::ctor_0(t_2.p(), c"example ".as_ptr(), rt::zeroed!(allocator_i8));
                                t_2.live()
                            },
                            {
                                to_string_i32(t_3.p(), example);
                                t_3.live()
                            },
                        );
                        t_1.live()
                    },
                );
            }
            let _gtest_trace_299 = rt::guard(&raw mut gtest_trace_299);
            let mut encoded = vector_u8::new();
            let _encoded = rt::guard(&raw mut encoded);
            EncodeInt32(example, &raw mut encoded);
            let mut tokenizer = rt::room!(CBORTokenizer);
            CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
            let _tokenizer = rt::guard(&raw mut tokenizer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::INT32".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &cbor_token_tag::INT32,
                    &CBORTokenizer::TokenTag(&raw const tokenizer),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            303,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"example".as_ptr(),
                    c"tokenizer.GetInt32()".as_ptr(),
                    &raw const example,
                    &CBORTokenizer::GetInt32(&raw const tokenizer),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            304,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            CBORTokenizer::Next(&raw mut tokenizer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::DONE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &cbor_token_tag::DONE,
                    &CBORTokenizer::TokenTag(&raw const tokenizer),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            306,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
    }
}

pub static EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test_test_info_() {
    *EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d9b7);
        string::ctor_0(t_1.p(), c"EncodeDecodeInt32Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RoundtripsAdditionalNegativeExamples".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    287,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                287,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                287,
            ),
            unique_ptr_d9b7::release({
                *t_4.p() = make_unique_183b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeInt32Test_RoundtripsAdditionalNegativeExamples_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16Test_RoundtripsEmpty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16Test_RoundtripsEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeString16Test_RoundtripsEmpty_Test),
    pub delete: unsafe fn(*mut EncodeDecodeString16Test_RoundtripsEmpty_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeString16Test_RoundtripsEmpty_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeString16Test_RoundtripsEmpty_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeString16Test_RoundtripsEmpty_Test),
    pub Setup: unsafe fn(*mut EncodeDecodeString16Test_RoundtripsEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeString16Test_RoundtripsEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeString16Test_RoundtripsEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeString16Test_RoundtripsEmpty_Test_vtable {
        destroy: EncodeDecodeString16Test_RoundtripsEmpty_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeString16Test_RoundtripsEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeString16Test_RoundtripsEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeString16Test_RoundtripsEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeDecodeString16Test_RoundtripsEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This roundtrips the empty utf16 string through the pair of EncodeString16 /
        // CBORTokenizer.
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeString16(span_const_u16::new(), &raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"encoded.size()".as_ptr(),
                &1,
                &vector_u8::size(&raw const encoded),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"2 << 5".as_ptr(),
                c"encoded[0]".as_ptr(),
                &(2 << 5),
                vector_u8::op_index(&raw mut encoded, 0),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING16".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::STRING16,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let decoded_string16_wirerep = CBORTokenizer::GetString16WireRep(&raw const tokenizer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(decoded_string16_wirerep.empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, string);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        327,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"decoded_string16_wirerep.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DONE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        329,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static EncodeDecodeString16Test_RoundtripsEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeString16Test_RoundtripsEmpty_Test_test_info_() {
    *EncodeDecodeString16Test_RoundtripsEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e323);
        string::ctor_0(t_1.p(), c"EncodeDecodeString16Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RoundtripsEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    313,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                313,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                313,
            ),
            unique_ptr_e323::release({
                *t_4.p() = make_unique_51b2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeString16Test_RoundtripsEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

// On the wire, we STRING16 is encoded as little endian (least
// significant byte first). The host may or may not be little endian,
// so this routine follows the advice in
// https://commandcenter.blogspot.com/2012/04/byte-order-fallacy.html.
pub unsafe fn String16WireRepToHost(ret: *mut __Cr_vector_u16_afb8d, in_: span_const_u8) {
    let _cmp = CmpEQImpl_usize_u32(in_.size() & 1, 0);
    rt::check!(_cmp, V8_Fatal, c"in.size() & 1 == 0u");
    *ret = __Cr_vector_u16_afb8d::new();
    let _host_out = rt::guard(ret);
    let mut ii: usize = 0;
    while ii < in_.size() {
        __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_ccd42(
            ret,
            &mut (((*in_.op_index(ii.wrapping_add(1)) as u16) << 8) | *in_.op_index(ii) as u16),
        );
        ii = ii.wrapping_add(2);
    }
    _host_out.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16Test_RoundtripsHelloWorld_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16Test_RoundtripsHelloWorld_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeString16Test_RoundtripsHelloWorld_Test),
    pub delete: unsafe fn(*mut EncodeDecodeString16Test_RoundtripsHelloWorld_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeString16Test_RoundtripsHelloWorld_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeString16Test_RoundtripsHelloWorld_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeString16Test_RoundtripsHelloWorld_Test),
    pub Setup:
        unsafe fn(*mut EncodeDecodeString16Test_RoundtripsHelloWorld_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeString16Test_RoundtripsHelloWorld_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeString16Test_RoundtripsHelloWorld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeString16Test_RoundtripsHelloWorld_Test_vtable {
        destroy: EncodeDecodeString16Test_RoundtripsHelloWorld_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeString16Test_RoundtripsHelloWorld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeString16Test_RoundtripsHelloWorld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeString16Test_RoundtripsHelloWorld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeDecodeString16Test_RoundtripsHelloWorld_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This roundtrips the hello world message which is given here in utf16
        // characters. 0xd83c, 0xdf0e: UTF16 encoding for the "Earth Globe Americas"
        // character, 🌎.
        let mut msg = array_u16_10 {
            __elems_: [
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
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeString16(span_const_u16::new_u16_10(&raw mut msg), &raw mut encoded);
        // This will be encoded as BYTE_STRING of length 20, so the 20 is encoded in
        // the additional info part of the initial byte. Payload is two bytes for each
        // UTF16 character.
        let initial_byte: u8 = (2 << 5) | 20;
        let encoded_expected = array_u8_21 {
            __elems_: [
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
                rt::temp!(t_2, ElementsAreArrayMatcher_u8);
                rt::temp!(t_1, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_1.p(), {
                    ElementsAreArray_array_u8_21(t_2.p(), &raw const encoded_expected);
                    t_2.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"encoded".as_ptr(),
                    &raw const encoded,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        // Now decode to complete the roundtrip.
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING16".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::STRING16,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        364,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        let mut decoded = rt::room!(__Cr_vector_u16_afb8d);
        String16WireRepToHost(&raw mut decoded, CBORTokenizer::GetString16WireRep(&raw const tokenizer));
        let _decoded = rt::guard(&raw mut decoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, ElementsAreArrayMatcher_u16);
                rt::temp!(t_9, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u16);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u16(t_9.p(), {
                    ElementsAreArray_array_u16_10(t_10.p(), &raw const msg);
                    t_10.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u16::call_vector_u16(
                    &raw mut gtest_ar,
                    t_9.live(),
                    c"decoded".as_ptr(),
                    &raw const decoded,
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DONE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        // For bonus points, we look at the decoded message in UTF8 as well so we can
        // easily see it on the terminal screen.
        let mut utf8_decoded = rt::room!(string);
        UTF16ToUTF8(&raw mut utf8_decoded, SpanFrom_vector_u16_void(&raw const decoded));
        let _utf8_decoded = rt::guard(&raw mut utf8_decoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_802f4(
                &raw mut gtest_ar,
                c"\"Hello, 🌎.\"".as_ptr(),
                c"utf8_decoded".as_ptr(),
                c"Hello, 🌎.".as_ptr() as *const [i8; 13],
                &raw const utf8_decoded,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        374,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static EncodeDecodeString16Test_RoundtripsHelloWorld_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeString16Test_RoundtripsHelloWorld_Test_test_info_() {
    *EncodeDecodeString16Test_RoundtripsHelloWorld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1860);
        string::ctor_0(t_1.p(), c"EncodeDecodeString16Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RoundtripsHelloWorld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    345,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                345,
            ),
            unique_ptr_1860::release({
                *t_4.p() = __Cr_make_unique_d6fc_712_1fd25e45f6e2d6fc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeString16Test_RoundtripsHelloWorld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16Test_Roundtrips500_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16Test_Roundtrips500_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeString16Test_Roundtrips500_Test),
    pub delete: unsafe fn(*mut EncodeDecodeString16Test_Roundtrips500_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeString16Test_Roundtrips500_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeString16Test_Roundtrips500_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeString16Test_Roundtrips500_Test),
    pub Setup: unsafe fn(*mut EncodeDecodeString16Test_Roundtrips500_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeString16Test_Roundtrips500_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeString16Test_Roundtrips500_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeString16Test_Roundtrips500_Test_vtable {
        destroy: EncodeDecodeString16Test_Roundtrips500_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeString16Test_Roundtrips500_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeString16Test_Roundtrips500_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeString16Test_Roundtrips500_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const EncodeDecodeString16Test_Roundtrips500_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // We roundtrip a message that has 250 16 bit values. Each of these are just
        // set to their index. 250 is interesting because the cbor spec uses a
        // BYTE_STRING of length 500 for one of their examples of how to encode the
        // start of it (section 2.1) so it's easy for us to look at the first three
        // bytes closely.
        let mut two_fifty = __Cr_vector_u16_afb8d::new();
        let _two_fifty = rt::guard(&raw mut two_fifty);
        let mut ii: u16 = 0;
        while ii < 250 {
            __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_701cc(&raw mut two_fifty, &raw const ii);
            ii = ii.wrapping_add(1);
        }
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeString16(span_const_u16::new_vector_u16_ref(&raw mut two_fifty), &raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u + 250u * 2".as_ptr(),
                c"encoded.size()".as_ptr(),
                &(3 + 250 * 2),
                &vector_u8::size(&raw const encoded),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"2 << 5 | 25".as_ptr(),
                c"encoded[0]".as_ptr(),
                &((2 << 5) | 25),
                vector_u8::op_index(&raw mut encoded, 0),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        393,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0x01".as_ptr(),
                c"encoded[1]".as_ptr(),
                &1,
                vector_u8::op_index(&raw mut encoded, 1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        394,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0xf4".as_ptr(),
                c"encoded[2]".as_ptr(),
                &0xf4,
                vector_u8::op_index(&raw mut encoded, 2),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        395,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Now decode to complete the roundtrip.
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING16".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::STRING16,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        399,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let mut decoded = rt::room!(__Cr_vector_u16_afb8d);
        String16WireRepToHost(&raw mut decoded, CBORTokenizer::GetString16WireRep(&raw const tokenizer));
        let _decoded = rt::guard(&raw mut decoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, ElementsAreArrayMatcher_u16);
                rt::temp!(t_16, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u16);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u16(t_16.p(), {
                    ElementsAreArray_vector_u16(t_17.p(), &raw const two_fifty);
                    t_17.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u16::call_vector_u16(
                    &raw mut gtest_ar,
                    t_16.live(),
                    c"decoded".as_ptr(),
                    &raw const decoded,
                );
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DONE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static EncodeDecodeString16Test_Roundtrips500_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeString16Test_Roundtrips500_Test_test_info_() {
    *EncodeDecodeString16Test_Roundtrips500_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c3ec_5c3ec);
        string::ctor_0(t_1.p(), c"EncodeDecodeString16Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Roundtrips500".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    377,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                377,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                377,
            ),
            __Cr_unique_ptr_c3ec_5c3ec::release({
                *t_4.p() = make_unique_cdf4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeString16Test_Roundtrips500_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16Test_ErrorCases_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16Test_ErrorCases_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeString16Test_ErrorCases_Test),
    pub delete: unsafe fn(*mut EncodeDecodeString16Test_ErrorCases_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeString16Test_ErrorCases_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeString16Test_ErrorCases_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeString16Test_ErrorCases_Test),
    pub Setup: unsafe fn(*mut EncodeDecodeString16Test_ErrorCases_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeString16Test_ErrorCases_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeString16Test_ErrorCases_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeString16Test_ErrorCases_Test_vtable {
        destroy: EncodeDecodeString16Test_ErrorCases_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeString16Test_ErrorCases_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeString16Test_ErrorCases_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeString16Test_ErrorCases_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const EncodeDecodeString16Test_ErrorCases_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut tests = rt::room!(__Cr_vector_TestCase_9bb8e);
        {
            rt::large_temp!(t_1, [EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase; 4]);
            let a_2 = t_1.p() as *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase;
            let t_6: [u8; 2] = [(2 << 5) | 1, b'a'];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*a_2).data,
                initializer_list_u8 { __begin_: &raw const t_6 as *const u8, __size_: 2 },
            );
            string::ctor_0(
                &raw mut (*a_2).msg,
                c"length must be divisible by 2 (but it's 1)".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            let v_3 = a_2.add(1);
            let t_7: [u8; 1] = [(2 << 5) | 29];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*v_3).data,
                initializer_list_u8 { __begin_: &raw const t_7 as *const u8, __size_: 1 },
            );
            string::ctor_0(
                &raw mut (*v_3).msg,
                c"additional info = 29 isn't recognized".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            let v_4 = a_2.add(2);
            let t_8: [u8; 9] = [(2 << 5) | 9, 1, 2, 3, 4, 5, 6, 7, 8];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*v_4).data,
                initializer_list_u8 { __begin_: &raw const t_8 as *const u8, __size_: 9 },
            );
            string::ctor_0(
                &raw mut (*v_4).msg,
                c"length (9) points just past the end of the test case".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            let v_5 = a_2.add(3);
            let t_9: [u8; 12] = [(2 << 5) | 27, 0x80, 0, 0, 0, 0, 0, 0, 0, b'a', b'b', b'c'];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*v_5).data,
                initializer_list_u8 { __begin_: &raw const t_9 as *const u8, __size_: 12 },
            );
            string::ctor_0(
                &raw mut (*v_5).msg,
                c"large length pointing past the end of the test case".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            __Cr_vector_TestCase_9bb8e::ctor(
                &raw mut tests,
                std__initializer_list_TestCase_a04d9 {
                    __begin_: t_1.live() as *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
                    __size_: 4,
                },
            );
        }
        let _tests = rt::guard(&raw mut tests);
        for test in rt::each(
            __Cr_vector_TestCase_9bb8e::begin(&raw mut tests).__i_,
            __Cr_vector_TestCase_9bb8e::end(&raw mut tests).__i_,
        ) {
            let mut gtest_trace_422 = rt::room!(ScopedTrace);
            ScopedTrace::ctor_string_ref(
                &raw mut gtest_trace_422,
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                422,
                &raw const (*test).msg,
            );
            let _gtest_trace_422 = rt::guard(&raw mut gtest_trace_422);
            let mut tokenizer = rt::room!(CBORTokenizer);
            CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const (*test).data));
            let _tokenizer = rt::guard(&raw mut tokenizer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::ERROR_VALUE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &cbor_token_tag::ERROR_VALUE,
                    &CBORTokenizer::TokenTag(&raw const tokenizer),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            424,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_14, Matcher_Status);
                    rt::temp!(t_13, PredicateFormatterFromMatcher_Matcher_Status);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_13.p(), {
                        StatusIs(t_14.p(), error::CBOR_INVALID_STRING16, 0);
                        t_14.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                        &raw mut gtest_ar,
                        t_13.live(),
                        c"tokenizer.Status()".as_ptr(),
                        &CBORTokenizer::Status(&raw const tokenizer),
                    );
                }
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            425,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
        }
    }
}

pub static EncodeDecodeString16Test_ErrorCases_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeString16Test_ErrorCases_Test_test_info_() {
    *EncodeDecodeString16Test_ErrorCases_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd49);
        string::ctor_0(t_1.p(), c"EncodeDecodeString16Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ErrorCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    407,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                407,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                407,
            ),
            unique_ptr_dd49::release({
                *t_4.p() = make_unique_2998();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeString16Test_ErrorCases_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    pub data: vector_u8,
    pub msg: string,
}

impl rt::Destroy for EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase) {
        EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase::dtor(this)
    }
}

impl EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_u8::ctor_vector_u8_ref(&raw mut (*this).data, &raw const (*p1).data);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).msg, &raw const (*p1).msg);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).msg);
        vector_u8::dtor(&raw mut (*this).data);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString8Test_RoundtripsHelloWorld_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString8Test_RoundtripsHelloWorld_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeString8Test_RoundtripsHelloWorld_Test),
    pub delete: unsafe fn(*mut EncodeDecodeString8Test_RoundtripsHelloWorld_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeString8Test_RoundtripsHelloWorld_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeString8Test_RoundtripsHelloWorld_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeString8Test_RoundtripsHelloWorld_Test),
    pub Setup:
        unsafe fn(*mut EncodeDecodeString8Test_RoundtripsHelloWorld_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeString8Test_RoundtripsHelloWorld_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeString8Test_RoundtripsHelloWorld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeString8Test_RoundtripsHelloWorld_Test_vtable {
        destroy: EncodeDecodeString8Test_RoundtripsHelloWorld_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeString8Test_RoundtripsHelloWorld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeString8Test_RoundtripsHelloWorld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeString8Test_RoundtripsHelloWorld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeDecodeString8Test_RoundtripsHelloWorld_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This roundtrips the hello world message which is given here in utf8
        // characters. 🌎 is a four byte utf8 character.
        let mut utf8_msg = rt::room!(string);
        string::ctor_0(&raw mut utf8_msg, c"Hello, 🌎.".as_ptr(), rt::zeroed!(allocator_i8));
        let _utf8_msg = rt::guard(&raw mut utf8_msg);
        let mut msg = rt::room!(vector_u8);
        vector_u8::ctor___wrap_iter_i8_ptr_0(
            &raw mut msg,
            string::begin(&raw mut utf8_msg),
            string::end(&raw mut utf8_msg),
        );
        let _msg = rt::guard(&raw mut msg);
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeString8(SpanFrom_string_ref(&raw const utf8_msg), &raw mut encoded);
        // This will be encoded as STRING of length 12, so the 12 is encoded in
        // the additional info part of the initial byte. Payload is one byte per
        // utf8 byte.
        let initial_byte: u8 = (3 << 5) | 12;
        let encoded_expected = array_u8_13 {
            __elems_: [initial_byte, b'H', b'e', b'l', b'l', b'o', b',', b' ', 0xF0, 0x9f, 0x8c, 0x8e, b'.'],
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, ElementsAreArrayMatcher_u8);
                rt::temp!(t_1, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_1.p(), {
                    ElementsAreArray_array_u8_13(t_2.p(), &raw const encoded_expected);
                    t_2.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"encoded".as_ptr(),
                    &raw const encoded,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        446,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        // Now decode to complete the roundtrip.
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING8".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::STRING8,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        450,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        let mut decoded = rt::room!(vector_u8);
        vector_u8::ctor___wrap_iter_const_u8_ptr_0(
            &raw mut decoded,
            CBORTokenizer::GetString8(&raw const tokenizer).begin(),
            CBORTokenizer::GetString8(&raw const tokenizer).end(),
        );
        let _decoded = rt::guard(&raw mut decoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, ElementsAreArrayMatcher_u8);
                rt::temp!(t_9, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_9.p(), {
                    ElementsAreArray_vector_u8(t_10.p(), &raw const msg);
                    t_10.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_9.live(),
                    c"decoded".as_ptr(),
                    &raw const decoded,
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DONE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        455,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static EncodeDecodeString8Test_RoundtripsHelloWorld_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeString8Test_RoundtripsHelloWorld_Test_test_info_() {
    *EncodeDecodeString8Test_RoundtripsHelloWorld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_05b9);
        string::ctor_0(t_1.p(), c"EncodeDecodeString8Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RoundtripsHelloWorld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                432,
            ),
            unique_ptr_05b9::release({
                *t_4.p() = make_unique_4bbf();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeString8Test_RoundtripsHelloWorld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString8Test_ErrorCases_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString8Test_ErrorCases_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeString8Test_ErrorCases_Test),
    pub delete: unsafe fn(*mut EncodeDecodeString8Test_ErrorCases_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeString8Test_ErrorCases_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeString8Test_ErrorCases_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeString8Test_ErrorCases_Test),
    pub Setup: unsafe fn(*mut EncodeDecodeString8Test_ErrorCases_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeString8Test_ErrorCases_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeString8Test_ErrorCases_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeString8Test_ErrorCases_Test_vtable {
        destroy: EncodeDecodeString8Test_ErrorCases_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeString8Test_ErrorCases_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeString8Test_ErrorCases_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeString8Test_ErrorCases_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const EncodeDecodeString8Test_ErrorCases_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut tests = rt::room!(__Cr_vector_TestCase_dd348);
        {
            rt::large_temp!(t_1, [EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase; 3]);
            let a_2 = t_1.p() as *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase;
            let t_5: [u8; 1] = [(3 << 5) | 29];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*a_2).data,
                initializer_list_u8 { __begin_: &raw const t_5 as *const u8, __size_: 1 },
            );
            string::ctor_0(
                &raw mut (*a_2).msg,
                c"additional info = 29 isn't recognized".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            let v_3 = a_2.add(1);
            let t_6: [u8; 9] = [(3 << 5) | 9, 1, 2, 3, 4, 5, 6, 7, 8];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*v_3).data,
                initializer_list_u8 { __begin_: &raw const t_6 as *const u8, __size_: 9 },
            );
            string::ctor_0(
                &raw mut (*v_3).msg,
                c"length (9) points just past the end of the test case".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            let v_4 = a_2.add(2);
            let t_7: [u8; 12] = [(3 << 5) | 27, 0x80, 0, 0, 0, 0, 0, 0, 0, b'a', b'b', b'c'];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*v_4).data,
                initializer_list_u8 { __begin_: &raw const t_7 as *const u8, __size_: 12 },
            );
            string::ctor_0(
                &raw mut (*v_4).msg,
                c"large length pointing past the end of the test case".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            __Cr_vector_TestCase_dd348::ctor(
                &raw mut tests,
                std__initializer_list_TestCase_c6583 {
                    __begin_: t_1.live() as *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
                    __size_: 3,
                },
            );
        }
        let _tests = rt::guard(&raw mut tests);
        for test in rt::each(
            __Cr_vector_TestCase_dd348::begin(&raw mut tests).__i_,
            __Cr_vector_TestCase_dd348::end(&raw mut tests).__i_,
        ) {
            let mut gtest_trace_471 = rt::room!(ScopedTrace);
            ScopedTrace::ctor_string_ref(
                &raw mut gtest_trace_471,
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                471,
                &raw const (*test).msg,
            );
            let _gtest_trace_471 = rt::guard(&raw mut gtest_trace_471);
            let mut tokenizer = rt::room!(CBORTokenizer);
            CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const (*test).data));
            let _tokenizer = rt::guard(&raw mut tokenizer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::ERROR_VALUE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &cbor_token_tag::ERROR_VALUE,
                    &CBORTokenizer::TokenTag(&raw const tokenizer),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            473,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_12, Matcher_Status);
                    rt::temp!(t_11, PredicateFormatterFromMatcher_Matcher_Status);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_11.p(), {
                        StatusIs(t_12.p(), error::CBOR_INVALID_STRING8, 0);
                        t_12.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                        &raw mut gtest_ar,
                        t_11.live(),
                        c"tokenizer.Status()".as_ptr(),
                        &CBORTokenizer::Status(&raw const tokenizer),
                    );
                }
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            474,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
    }
}

pub static EncodeDecodeString8Test_ErrorCases_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeString8Test_ErrorCases_Test_test_info_() {
    *EncodeDecodeString8Test_ErrorCases_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_636a);
        string::ctor_0(t_1.p(), c"EncodeDecodeString8Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ErrorCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    458,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                458,
            ),
            unique_ptr_636a::release({
                *t_4.p() = make_unique_a9d8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeString8Test_ErrorCases_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    pub data: vector_u8,
    pub msg: string,
}

impl rt::Destroy for EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase) {
        EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase::dtor(this)
    }
}

impl EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_u8::ctor_vector_u8_ref(&raw mut (*this).data, &raw const (*p1).data);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).msg, &raw const (*p1).msg);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).msg);
        vector_u8::dtor(&raw mut (*this).data);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test),
    pub delete: unsafe fn(*mut EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test),
    pub SetUp: unsafe fn(*mut EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test),
    pub TearDown: unsafe fn(*mut EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test),
    pub TestBody: unsafe fn(*mut EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test),
    pub Setup:
        unsafe fn(*mut EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test_vtable {
        destroy: EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test::dtor,
        delete: |p0| unsafe {
            EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut examples = rt::room!(vector_pair_string_string);
        {
            rt::large_temp!(t_1, [pair_string_string; 3]);
            let a_2 = t_1.p() as *mut pair_string_string;
            pair_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_4965e(
                a_2,
                c"Hello, world.".as_ptr() as *const [i8; 14],
                c"Hello, world.".as_ptr() as *const [i8; 14],
            );
            pair_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_5c58d(
                a_2.add(1),
                c"Above: \xdcber".as_ptr() as *const [i8; 12],
                c"Above: Über".as_ptr() as *const [i8; 13],
            );
            pair_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_73662(
                a_2.add(2),
                c"\xa5 500 are about \xa3 3.50; a y with umlaut is \xff".as_ptr() as *const [i8; 45],
                c"¥ 500 are about £ 3.50; a y with umlaut is ÿ".as_ptr() as *const [i8; 48],
            );
            vector_pair_string_string::__Cr_ctor_initializer_list_pair_string_string_8eb35(
                &raw mut examples,
                initializer_list_pair_string_string { __begin_: t_1.live() as *const pair_string_string, __size_: 3 },
            );
        }
        let _examples = rt::guard(&raw mut examples);
        for example in rt::each(
            vector_pair_string_string::__Cr_begin_5f106(&raw mut examples).__i_,
            vector_pair_string_string::__Cr_end_7b29e(&raw mut examples).__i_,
        ) {
            let latin1: *const string = &raw const (*example).first;
            let expected_utf8: *const string = &raw const (*example).second;
            let mut encoded = vector_u8::new();
            let _encoded = rt::guard(&raw mut encoded);
            EncodeFromLatin1(SpanFrom_string_ref(latin1), &raw mut encoded);
            let mut tokenizer = rt::room!(CBORTokenizer);
            CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
            let _tokenizer = rt::guard(&raw mut tokenizer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::STRING8".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &cbor_token_tag::STRING8,
                    &CBORTokenizer::TokenTag(&raw const tokenizer),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_5, AssertHelper);
                        Message::ctor(t_3.p());
                        let a_4 = t_3.live() as *const Message;
                        AssertHelper::ctor(
                            t_5.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            493,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                }
            }
            let mut decoded = rt::room!(vector_u8);
            vector_u8::ctor___wrap_iter_const_u8_ptr_0(
                &raw mut decoded,
                CBORTokenizer::GetString8(&raw const tokenizer).begin(),
                CBORTokenizer::GetString8(&raw const tokenizer).end(),
            );
            let _decoded = rt::guard(&raw mut decoded);
            let mut decoded_str = rt::room!(string);
            string::ctor___wrap_iter_u8_ptr_0(
                &raw mut decoded_str,
                vector_u8::begin(&raw mut decoded),
                vector_u8::end(&raw mut decoded),
                rt::zeroed!(allocator_i8),
            );
            let _decoded_str = rt::guard(&raw mut decoded_str);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, EqMatcher_string);
                    rt::temp!(t_6, PredicateFormatterFromMatcher_EqMatcher_string);
                    MakePredicateFormatterFromMatcher_EqMatcher_string(t_6.p(), {
                        Eq_string(t_7.p(), {
                            string::__Cr_ctor_string_ref_366d5(t_8.p(), expected_utf8);
                            t_8.live()
                        });
                        t_7.live()
                    });
                    PredicateFormatterFromMatcher_EqMatcher_string::call_string(
                        &raw mut gtest_ar,
                        t_6.live(),
                        c"decoded_str".as_ptr(),
                        &raw const decoded_str,
                    );
                }
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            497,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
    }
}

pub static EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test_test_info_() {
    *EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f604);
        string::ctor_0(t_1.p(), c"EncodeFromLatin1Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConvertsToUTF8IfNeeded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    478,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                478,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                478,
            ),
            unique_ptr_f604::release({
                *t_4.p() = make_unique_83c9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeFromLatin1Test_ConvertsToUTF8IfNeeded_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test),
    pub delete: unsafe fn(*mut EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test),
    pub SetUp: unsafe fn(*mut EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test),
    pub TearDown: unsafe fn(*mut EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test),
    pub TestBody: unsafe fn(*mut EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test),
    pub Setup: unsafe fn(*mut EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test_vtable {
        destroy: EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test::dtor,
        delete: |p0| unsafe {
            EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut ascii = rt::room!(__Cr_vector_u16_afb8d);
        __Cr_vector_u16_afb8d::ctor_initializer_list_u16(
            &raw mut ascii,
            initializer_list_u16 {
                __begin_: &[b'e' as u16, b'a' as u16, b's' as u16, b'y' as u16] as *const [u16; 4] as *const u16,
                __size_: 4,
            },
        );
        let _ascii = rt::guard(&raw mut ascii);
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeFromUTF16(span_const_u16::new_vector_u16_ref(&raw mut ascii), &raw mut encoded);
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING8".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::STRING8,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        507,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut decoded = rt::room!(vector_u8);
        vector_u8::ctor___wrap_iter_const_u8_ptr_0(
            &raw mut decoded,
            CBORTokenizer::GetString8(&raw const tokenizer).begin(),
            CBORTokenizer::GetString8(&raw const tokenizer).end(),
        );
        let _decoded = rt::guard(&raw mut decoded);
        let mut decoded_str = rt::room!(string);
        string::ctor___wrap_iter_u8_ptr_0(
            &raw mut decoded_str,
            vector_u8::begin(&raw mut decoded),
            vector_u8::end(&raw mut decoded),
            rt::zeroed!(allocator_i8),
        );
        let _decoded_str = rt::guard(&raw mut decoded_str);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_EqMatcher_const_i8_ptr::call_string(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_EqMatcher_const_i8_ptr(Eq_const_i8_ptr(c"easy".as_ptr())),
                c"decoded_str".as_ptr(),
                &raw const decoded_str,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        511,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test_test_info_() {
    *EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d1ff);
        string::ctor_0(t_1.p(), c"EncodeFromUTF16Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConvertsToUTF8IfEasy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    501,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                501,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                501,
            ),
            unique_ptr_d1ff::release({
                *t_4.p() = make_unique_fac8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeFromUTF16Test_ConvertsToUTF8IfEasy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test),
    pub delete: unsafe fn(*mut EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test),
    pub SetUp: unsafe fn(*mut EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test),
    pub TearDown: unsafe fn(*mut EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test),
    pub TestBody: unsafe fn(*mut EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test),
    pub Setup:
        unsafe fn(*mut EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test_vtable {
        destroy: EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test::dtor,
        delete: |p0| unsafe {
            EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Since this message contains non-ASCII characters, the routine is
        // forced to encode as UTF16. We see this below by checking that the
        // token tag is STRING16.
        let mut msg = rt::room!(__Cr_vector_u16_afb8d);
        __Cr_vector_u16_afb8d::ctor_initializer_list_u16(
            &raw mut msg,
            initializer_list_u16 {
                __begin_: &[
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
                ] as *const [u16; 10] as *const u16,
                __size_: 10,
            },
        );
        let _msg = rt::guard(&raw mut msg);
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeFromUTF16(span_const_u16::new_vector_u16_ref(&raw mut msg), &raw mut encoded);
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING16".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::STRING16,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        524,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut decoded = rt::room!(__Cr_vector_u16_afb8d);
        String16WireRepToHost(&raw mut decoded, CBORTokenizer::GetString16WireRep(&raw const tokenizer));
        let _decoded = rt::guard(&raw mut decoded);
        let mut utf8_decoded = rt::room!(string);
        UTF16ToUTF8(&raw mut utf8_decoded, SpanFrom_vector_u16_void(&raw const decoded));
        let _utf8_decoded = rt::guard(&raw mut utf8_decoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_802f4(
                &raw mut gtest_ar,
                c"\"Hello, 🌎.\"".as_ptr(),
                c"utf8_decoded".as_ptr(),
                c"Hello, 🌎.".as_ptr() as *const [i8; 13],
                &raw const utf8_decoded,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        528,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test_test_info_() {
    *EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d59d);
        string::ctor_0(t_1.p(), c"EncodeFromUTF16Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EncodesAsString16IfNeeded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    514,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                514,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                514,
            ),
            unique_ptr_d59d::release({
                *t_4.p() = make_unique_e7f0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeFromUTF16Test_EncodesAsString16IfNeeded_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test),
    pub delete: unsafe fn(*mut EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test),
    pub Setup:
        unsafe fn(*mut EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test_vtable {
        destroy: EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut binary = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut binary,
            initializer_list_u8 {
                __begin_: &[b'H', b'e', b'l', b'l', b'o', b',', b' ', b'w', b'o', b'r', b'l', b'd', b'.']
                    as *const [u8; 13] as *const u8,
                __size_: 13,
            },
        );
        let _binary = rt::guard(&raw mut binary);
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeBinary(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut binary), &raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_3 = rt::room!(array_u8_15);
                rt::temp!(t_2, ElementsAreArrayMatcher_u8);
                rt::temp!(t_1, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_1.p(), {
                    ElementsAreArray_array_u8_15(t_2.p(), {
                        t_3 = array_u8_15 {
                            __elems_: [
                                (6 << 5) | 22,
                                (2 << 5) | 13,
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
                        &raw const t_3
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"encoded".as_ptr(),
                    &raw const encoded,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        545,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut decoded = vector_u8::new();
        let _decoded = rt::guard(&raw mut decoded);
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::BINARY".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::BINARY,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        548,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_11, Matcher_Status);
                rt::temp!(t_10, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_10.p(), {
                    StatusIsOk(t_11.p());
                    t_11.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_10.live(),
                    c"tokenizer.Status()".as_ptr(),
                    &CBORTokenizer::Status(&raw const tokenizer),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        549,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            rt::temp!(t_15, vector_u8);
            vector_u8::ctor___wrap_iter_const_u8_ptr_0(
                t_15.p(),
                CBORTokenizer::GetBinary(&raw const tokenizer).begin(),
                CBORTokenizer::GetBinary(&raw const tokenizer).end(),
            );
            vector_u8::__Cr_op_assign_vector_u8_ref_1d503(&raw mut decoded, t_15.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, ElementsAreArrayMatcher_u8);
                rt::temp!(t_16, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_16.p(), {
                    ElementsAreArray_vector_u8(t_17.p(), &raw const binary);
                    t_17.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_16.live(),
                    c"decoded".as_ptr(),
                    &raw const decoded,
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        552,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DONE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        554,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test_test_info_() {
    *EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cde5);
        string::ctor_0(t_1.p(), c"EncodeDecodeBinaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RoundtripsHelloWorld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    534,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                534,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                534,
            ),
            unique_ptr_cde5::release({
                *t_4.p() = make_unique_0151();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeBinaryTest_RoundtripsHelloWorld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeBinaryTest_ErrorCases_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeBinaryTest_ErrorCases_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeBinaryTest_ErrorCases_Test),
    pub delete: unsafe fn(*mut EncodeDecodeBinaryTest_ErrorCases_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeBinaryTest_ErrorCases_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeBinaryTest_ErrorCases_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeBinaryTest_ErrorCases_Test),
    pub Setup: unsafe fn(*mut EncodeDecodeBinaryTest_ErrorCases_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeBinaryTest_ErrorCases_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeBinaryTest_ErrorCases_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeBinaryTest_ErrorCases_Test_vtable {
        destroy: EncodeDecodeBinaryTest_ErrorCases_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeBinaryTest_ErrorCases_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeBinaryTest_ErrorCases_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeBinaryTest_ErrorCases_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const EncodeDecodeBinaryTest_ErrorCases_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut tests = rt::room!(__Cr_vector_TestCase_a292e);
        {
            rt::temp!(t_1, [EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase; 1]);
            let a_2 = t_1.p() as *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase;
            let t_3: [u8; 10] = [(6 << 5) | 22, (2 << 5) | 27, 0x80, 0, 0, 0, 0, 0, 0, 0];
            vector_u8::ctor_initializer_list_u8(
                &raw mut (*a_2).data,
                initializer_list_u8 { __begin_: &raw const t_3 as *const u8, __size_: 10 },
            );
            string::ctor_0(
                &raw mut (*a_2).msg,
                c"large length pointing past the end of the test case".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            __Cr_vector_TestCase_a292e::ctor(
                &raw mut tests,
                std__initializer_list_TestCase_94462 {
                    __begin_: t_1.live() as *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
                    __size_: 1,
                },
            );
        }
        let _tests = rt::guard(&raw mut tests);
        for test in rt::each(
            __Cr_vector_TestCase_a292e::begin(&raw mut tests).__i_,
            __Cr_vector_TestCase_a292e::end(&raw mut tests).__i_,
        ) {
            let mut gtest_trace_568 = rt::room!(ScopedTrace);
            ScopedTrace::ctor_string_ref(
                &raw mut gtest_trace_568,
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                568,
                &raw const (*test).msg,
            );
            let _gtest_trace_568 = rt::guard(&raw mut gtest_trace_568);
            let mut tokenizer = rt::room!(CBORTokenizer);
            CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const (*test).data));
            let _tokenizer = rt::guard(&raw mut tokenizer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::ERROR_VALUE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &cbor_token_tag::ERROR_VALUE,
                    &CBORTokenizer::TokenTag(&raw const tokenizer),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            570,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_8, Matcher_Status);
                    rt::temp!(t_7, PredicateFormatterFromMatcher_Matcher_Status);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_7.p(), {
                        StatusIs(t_8.p(), error::CBOR_INVALID_BINARY, 0);
                        t_8.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                        &raw mut gtest_ar,
                        t_7.live(),
                        c"tokenizer.Status()".as_ptr(),
                        &CBORTokenizer::Status(&raw const tokenizer),
                    );
                }
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            571,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
    }
}

pub static EncodeDecodeBinaryTest_ErrorCases_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeBinaryTest_ErrorCases_Test_test_info_() {
    *EncodeDecodeBinaryTest_ErrorCases_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_47b9);
        string::ctor_0(t_1.p(), c"EncodeDecodeBinaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ErrorCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                557,
            ),
            unique_ptr_47b9::release({
                *t_4.p() = make_unique_f062();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeBinaryTest_ErrorCases_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    pub data: vector_u8,
    pub msg: string,
}

impl rt::Destroy for EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase) {
        EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase::dtor(this)
    }
}

impl EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_u8::ctor_vector_u8_ref(&raw mut (*this).data, &raw const (*p1).data);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).msg, &raw const (*p1).msg);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).msg);
        vector_u8::dtor(&raw mut (*this).data);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test),
    pub delete: unsafe fn(*mut EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test),
    pub Setup: unsafe fn(
        *mut EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test_vtable {
        destroy: EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kOriginalValue: f64 = 1.0 / 3.0;
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        EncodeDouble(kOriginalValue, &raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_3 = rt::room!(array_u8_9);
                rt::temp!(t_2, ElementsAreArrayMatcher_u8);
                rt::temp!(t_1, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_1.p(), {
                    ElementsAreArray_array_u8_9(t_2.p(), {
                        t_3 = array_u8_9 { __elems_: [(7 << 5) | 27, 0x3f, 0xd5, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55] };
                        &raw const t_3
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"encoded".as_ptr(),
                    &raw const encoded,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        591,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Reverse direction: decode and compare with original value.
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DOUBLE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DOUBLE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        595,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_FloatingEqMatcher_f64::call_f64(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_FloatingEqMatcher_f64(DoubleEq(kOriginalValue)),
                c"tokenizer.GetDouble()".as_ptr(),
                &CBORTokenizer::GetDouble(&raw const tokenizer),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        596,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DONE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        598,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test_test_info_() {
    *EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a1e);
        string::ctor_0(t_1.p(), c"EncodeDecodeDoubleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RoundtripsWikipediaExample".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    578,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                578,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                578,
            ),
            unique_ptr_2a1e::release({
                *t_4.p() = make_unique_f22f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeDoubleTest_RoundtripsWikipediaExample_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test),
    pub delete: unsafe fn(*mut EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test),
    pub Setup: unsafe fn(
        *mut EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test_vtable {
        destroy: EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut examples = rt::room!(vector_f64);
        vector_f64::ctor_initializer_list_f64(
            &raw mut examples,
            initializer_list_f64 {
                __begin_: &[0.0f64, 1.0, -1.0, 3.1415, f64::MIN_POSITIVE, f64::MAX, f64::INFINITY, f64::NAN]
                    as *const [f64; 8] as *const f64,
                __size_: 8,
            },
        );
        let _examples = rt::guard(&raw mut examples);
        for example in rt::values(vector_f64::begin(&raw mut examples).__i_, vector_f64::end(&raw mut examples).__i_) {
            let mut gtest_trace_611 = rt::room!(ScopedTrace);
            {
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_1, string);
                ScopedTrace::ctor_string_ref(
                    &raw mut gtest_trace_611,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                    611,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                            t_1.p(),
                            {
                                string::ctor_0(t_2.p(), c"example ".as_ptr(), rt::zeroed!(allocator_i8));
                                t_2.live()
                            },
                            {
                                to_string_f64(t_3.p(), example);
                                t_3.live()
                            },
                        );
                        t_1.live()
                    },
                );
            }
            let _gtest_trace_611 = rt::guard(&raw mut gtest_trace_611);
            let mut encoded = vector_u8::new();
            let _encoded = rt::guard(&raw mut encoded);
            EncodeDouble(example, &raw mut encoded);
            let mut tokenizer = rt::room!(CBORTokenizer);
            CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const encoded));
            let _tokenizer = rt::guard(&raw mut tokenizer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::DOUBLE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &cbor_token_tag::DOUBLE,
                    &CBORTokenizer::TokenTag(&raw const tokenizer),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            615,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            if isnan_f64(example) {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(isnan_f64(CBORTokenizer::GetDouble(
                            &raw const tokenizer,
                        ))),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_7, Message);
                            rt::temp!(t_10, string);
                            rt::temp!(t_9, AssertHelper);
                            Message::ctor(t_7.p());
                            let a_8 = t_7.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_9.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                                    __size_: 55,
                                },
                                617,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_10.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"std::isnan(tokenizer.GetDouble())".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_10.live()
                                }),
                            );
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher_FloatingEqMatcher_f64::call_f64(
                        &raw mut gtest_ar,
                        &MakePredicateFormatterFromMatcher_FloatingEqMatcher_f64(DoubleEq(example)),
                        c"tokenizer.GetDouble()".as_ptr(),
                        &CBORTokenizer::GetDouble(&raw const tokenizer),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_11, Message);
                            rt::temp!(t_13, AssertHelper);
                            Message::ctor(t_11.p());
                            let a_12 = t_11.live() as *const Message;
                            AssertHelper::ctor(
                                t_13.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                                619,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_13.live(), a_12);
                        }
                    }
                }
            }
            CBORTokenizer::Next(&raw mut tokenizer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                    &raw mut gtest_ar,
                    c"CBORTokenTag::DONE".as_ptr(),
                    c"tokenizer.TokenTag()".as_ptr(),
                    &cbor_token_tag::DONE,
                    &CBORTokenizer::TokenTag(&raw const tokenizer),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_14, Message);
                        rt::temp!(t_16, AssertHelper);
                        Message::ctor(t_14.p());
                        let a_15 = t_14.live() as *const Message;
                        AssertHelper::ctor(
                            t_16.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            621,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                }
            }
        }
    }
}

pub static EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test_test_info_() {
    *EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4a3c);
        string::ctor_0(t_1.p(), c"EncodeDecodeDoubleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RoundtripsAdditionalExamples".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    601,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                601,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                601,
            ),
            unique_ptr_4a3c::release({
                *t_4.p() = make_unique_ef54();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeDoubleTest_RoundtripsAdditionalExamples_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test_vtable {
    pub destroy: unsafe fn(*mut EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test),
    pub delete: unsafe fn(*mut EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test),
    pub SetUp: unsafe fn(*mut EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test),
    pub TearDown: unsafe fn(*mut EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test),
    pub TestBody: unsafe fn(*mut EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test),
    pub Setup: unsafe fn(
        *mut EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test_vtable {
        destroy: EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test::dtor,
        delete: |p0| unsafe {
            EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This encodes and decodes the following message, which has some nesting
        // and therefore envelopes.
        //  { "inner": { "foo" : "bar" } }
        // The decoding is done with the Tokenizer,
        // and we test both ::GetEnvelopeContents and GetEnvelope here.
        let mut message = vector_u8::new();
        let _message = rt::guard(&raw mut message);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut message);
        let pos_after_header = vector_u8::size(&raw const message);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut message, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"inner".as_ptr()), &raw mut message);
        let pos_inside_inner = vector_u8::size(&raw const message);
        let mut inner_envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut inner_envelope, &raw mut message);
        let pos_inside_inner_contents = vector_u8::size(&raw const message);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut message, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"foo".as_ptr()), &raw mut message);
        EncodeString8(SpanFrom(c"bar".as_ptr()), &raw mut message);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut message, &mut EncodeStop());
        let pos_after_inner = vector_u8::size(&raw const message);
        EnvelopeEncoder::EncodeStop(&raw mut inner_envelope, &raw mut message);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut message, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut message);
        let mut tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut tokenizer, SpanFrom_vector_u8_void(&raw const message));
        let _tokenizer = rt::guard(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::ENVELOPE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::ENVELOPE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        651,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"message.size()".as_ptr(),
                c"tokenizer.GetEnvelope().size()".as_ptr(),
                &vector_u8::size(&raw const message),
                &CBORTokenizer::GetEnvelope(&raw const tokenizer).size(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        652,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_const_u8_ptr(
                &raw mut gtest_ar,
                c"message.data()".as_ptr(),
                c"tokenizer.GetEnvelope().data()".as_ptr(),
                &vector_u8::data(&raw mut message),
                &CBORTokenizer::GetEnvelope(&raw const tokenizer).data(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        653,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_const_u8_ptr(
                &raw mut gtest_ar,
                c"message.data() + pos_after_header".as_ptr(),
                c"tokenizer.GetEnvelopeContents().data()".as_ptr(),
                &vector_u8::data(&raw mut message).add(pos_after_header),
                &CBORTokenizer::GetEnvelopeContents(&raw const tokenizer).data(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        655,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"message.size() - pos_after_header".as_ptr(),
                c"tokenizer.GetEnvelopeContents().size()".as_ptr(),
                &vector_u8::size(&raw const message).wrapping_sub(pos_after_header),
                &CBORTokenizer::GetEnvelopeContents(&raw const tokenizer).size(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        657,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        CBORTokenizer::EnterEnvelope(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::MAP_START".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::MAP_START,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        659,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING8".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::STRING8,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        661,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, string);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_08ebe(
                    &raw mut gtest_ar,
                    c"\"inner\"".as_ptr(),
                    c"std::string(tokenizer.GetString8().begin(), tokenizer.GetString8().end())".as_ptr(),
                    c"inner".as_ptr() as *const [i8; 6],
                    {
                        string::ctor___wrap_iter_const_u8_ptr_0(
                            t_22.p(),
                            CBORTokenizer::GetString8(&raw const tokenizer).begin(),
                            CBORTokenizer::GetString8(&raw const tokenizer).end(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_22.live()
                    },
                );
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        663,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::ENVELOPE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::ENVELOPE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        665,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_const_u8_ptr(
                &raw mut gtest_ar,
                c"message.data() + pos_inside_inner".as_ptr(),
                c"tokenizer.GetEnvelope().data()".as_ptr(),
                &vector_u8::data(&raw mut message).add(pos_inside_inner),
                &CBORTokenizer::GetEnvelope(&raw const tokenizer).data(),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        666,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pos_after_inner - pos_inside_inner".as_ptr(),
                c"tokenizer.GetEnvelope().size()".as_ptr(),
                &pos_after_inner.wrapping_sub(pos_inside_inner),
                &CBORTokenizer::GetEnvelope(&raw const tokenizer).size(),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        667,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_const_u8_ptr(
                &raw mut gtest_ar,
                c"message.data() + pos_inside_inner_contents".as_ptr(),
                c"tokenizer.GetEnvelopeContents().data()".as_ptr(),
                &vector_u8::data(&raw mut message).add(pos_inside_inner_contents),
                &CBORTokenizer::GetEnvelopeContents(&raw const tokenizer).data(),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        669,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pos_after_inner - pos_inside_inner_contents".as_ptr(),
                c"tokenizer.GetEnvelopeContents().size()".as_ptr(),
                &pos_after_inner.wrapping_sub(pos_inside_inner_contents),
                &CBORTokenizer::GetEnvelopeContents(&raw const tokenizer).size(),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        671,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        CBORTokenizer::EnterEnvelope(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::MAP_START".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::MAP_START,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        673,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
                return;
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING8".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::STRING8,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor(
                        t_46.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        675,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_47, string);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_891de(
                    &raw mut gtest_ar,
                    c"\"foo\"".as_ptr(),
                    c"std::string(tokenizer.GetString8().begin(), tokenizer.GetString8().end())".as_ptr(),
                    c"foo".as_ptr() as *const [i8; 4],
                    {
                        string::ctor___wrap_iter_const_u8_ptr_0(
                            t_47.p(),
                            CBORTokenizer::GetString8(&raw const tokenizer).begin(),
                            CBORTokenizer::GetString8(&raw const tokenizer).end(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_47.live()
                    },
                );
            }
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        677,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::STRING8".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::STRING8,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        679,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_54, string);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_891de(
                    &raw mut gtest_ar,
                    c"\"bar\"".as_ptr(),
                    c"std::string(tokenizer.GetString8().begin(), tokenizer.GetString8().end())".as_ptr(),
                    c"bar".as_ptr() as *const [i8; 4],
                    {
                        string::ctor___wrap_iter_const_u8_ptr_0(
                            t_54.p(),
                            CBORTokenizer::GetString8(&raw const tokenizer).begin(),
                            CBORTokenizer::GetString8(&raw const tokenizer).end(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_54.live()
                    },
                );
            }
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        681,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::STOP".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::STOP,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        683,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
                return;
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::STOP".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::STOP,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        685,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
                return;
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"CBORTokenTag::DONE".as_ptr(),
                c"tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::DONE,
                &CBORTokenizer::TokenTag(&raw const tokenizer),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        687,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
                return;
            }
        }
    }
}

pub static EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test_test_info_() {
    *EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_111e);
        string::ctor_0(t_1.p(), c"EncodeDecodeEnvelopesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MessageWithNestingAndEnvelopeContentsAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    625,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                625,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                625,
            ),
            unique_ptr_111e::release({
                *t_4.p() = __Cr_make_unique_136b_712_5136b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EncodeDecodeEnvelopesTest_MessageWithNestingAndEnvelopeContentsAccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONToCBOREncoderTest_SevenBitStrings_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONToCBOREncoderTest_SevenBitStrings_Test_vtable {
    pub destroy: unsafe fn(*mut JSONToCBOREncoderTest_SevenBitStrings_Test),
    pub delete: unsafe fn(*mut JSONToCBOREncoderTest_SevenBitStrings_Test),
    pub SetUp: unsafe fn(*mut JSONToCBOREncoderTest_SevenBitStrings_Test),
    pub TearDown: unsafe fn(*mut JSONToCBOREncoderTest_SevenBitStrings_Test),
    pub TestBody: unsafe fn(*mut JSONToCBOREncoderTest_SevenBitStrings_Test),
    pub Setup: unsafe fn(*mut JSONToCBOREncoderTest_SevenBitStrings_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSONToCBOREncoderTest_SevenBitStrings_Test_VTABLE: rt::Const<(
    rt::VTable<JSONToCBOREncoderTest_SevenBitStrings_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSONToCBOREncoderTest_SevenBitStrings_Test_vtable {
        destroy: JSONToCBOREncoderTest_SevenBitStrings_Test::dtor,
        delete: |p0| unsafe {
            JSONToCBOREncoderTest_SevenBitStrings_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSONToCBOREncoderTest_SevenBitStrings_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSONToCBOREncoderTest_SevenBitStrings_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JSONToCBOREncoderTest_SevenBitStrings_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // When a string can be represented as 7 bit ASCII, the encoder will use the
        // STRING (major Type 3) type, so the actual characters end up as bytes on the
        // wire.
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut status = Status::new();
        let mut encoder = NewCBOREncoder(&raw mut encoded, &raw mut status);
        let _encoder = rt::guard(&raw mut encoder);
        let mut utf16 = rt::room!(__Cr_vector_u16_afb8d);
        __Cr_vector_u16_afb8d::ctor_initializer_list_u16(
            &raw mut utf16,
            initializer_list_u16 {
                __begin_: &[b'f' as u16, b'o' as u16, b'o' as u16] as *const [u16; 3] as *const u16,
                __size_: 3,
            },
        );
        let _utf16 = rt::guard(&raw mut utf16);
        let this_1 = encoder.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleString16)(
            this_1,
            span_const_u16::new_vector_u16_ref(&raw mut utf16),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher_Status);
                rt::temp!(t_2, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_2.p(), {
                    StatusIsOk(t_3.p());
                    t_3.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        703,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_9 = rt::room!(array_u8_4);
                rt::temp!(t_8, ElementsAreArrayMatcher_u8);
                rt::temp!(t_7, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_7.p(), {
                    ElementsAreArray_array_u8_4(t_8.p(), {
                        t_9 = array_u8_4 { __elems_: [(3 << 5) | 3, b'f', b'o', b'o'] };
                        &raw const t_9
                    });
                    t_8.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_7.live(),
                    c"encoded".as_ptr(),
                    &raw const encoded,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        708,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static JSONToCBOREncoderTest_SevenBitStrings_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSONToCBOREncoderTest_SevenBitStrings_Test_test_info_() {
    *JSONToCBOREncoderTest_SevenBitStrings_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9c2e);
        string::ctor_0(t_1.p(), c"JSONToCBOREncoderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SevenBitStrings".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    694,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                694,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                694,
            ),
            unique_ptr_9c2e::release({
                *t_4.p() = make_unique_742e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSONToCBOREncoderTest_SevenBitStrings_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonCborRoundtrip_EncodingDecoding_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonCborRoundtrip_EncodingDecoding_Test_vtable {
    pub destroy: unsafe fn(*mut JsonCborRoundtrip_EncodingDecoding_Test),
    pub delete: unsafe fn(*mut JsonCborRoundtrip_EncodingDecoding_Test),
    pub SetUp: unsafe fn(*mut JsonCborRoundtrip_EncodingDecoding_Test),
    pub TearDown: unsafe fn(*mut JsonCborRoundtrip_EncodingDecoding_Test),
    pub TestBody: unsafe fn(*mut JsonCborRoundtrip_EncodingDecoding_Test),
    pub Setup: unsafe fn(*mut JsonCborRoundtrip_EncodingDecoding_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonCborRoundtrip_EncodingDecoding_Test_VTABLE: rt::Const<(
    rt::VTable<JsonCborRoundtrip_EncodingDecoding_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonCborRoundtrip_EncodingDecoding_Test_vtable {
        destroy: JsonCborRoundtrip_EncodingDecoding_Test::dtor,
        delete: |p0| unsafe {
            JsonCborRoundtrip_EncodingDecoding_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonCborRoundtrip_EncodingDecoding_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonCborRoundtrip_EncodingDecoding_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JsonCborRoundtrip_EncodingDecoding_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Hits all the cases except binary and error in ParserHandler, first
        // parsing a JSON message into CBOR, then parsing it back from CBOR into JSON.
        let mut json = rt::room!(string);
        string::ctor_0(&raw mut json, c"{\"string\":\"Hello, \\ud83c\\udf0e.\",\"double\":3.1415,\"int\":1,\"negative int\":-1,\"bool\":true,\"null\":null,\"array\":[1,2,3]}".as_ptr(), rt::zeroed!(allocator_i8));
        let _json = rt::guard(&raw mut json);
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut status = Status::new();
        let mut encoder = NewCBOREncoder(&raw mut encoded, &raw mut status);
        let _encoder = rt::guard(&raw mut encoder);
        let ascii_in = SpanFrom_string_ref(&raw const json);
        ParseJSON(ascii_in, encoder.get());
        let mut expected = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut expected,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x18, 0x5a, 0, 0, 0, 95] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _expected = rt::guard(&raw mut expected);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut expected, &mut 0xbf);
        EncodeString8(SpanFrom(c"string".as_ptr()), &raw mut expected);
        // This is followed by the encoded string for "Hello, 🌎."
        // So, it's the same bytes that we tested above in
        // EncodeDecodeString16Test.RoundtripsHelloWorld.
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut expected, &mut ((2 << 5) | 20));
        let mut range_1 = array_u8_20 {
            __elems_: [b'H', 0, b'e', 0, b'l', 0, b'l', 0, b'o', 0, b',', 0, b' ', 0, 0x3c, 0xd8, 0x0e, 0xdf, b'.', 0],
        };
        for ch in rt::values(array_u8_20::begin(&raw mut range_1).__i_, array_u8_20::end(&raw mut range_1).__i_) {
            vector_u8::__Cr_push_back_u8_ref_b487e(&raw mut expected, &raw const ch);
        }
        EncodeString8(SpanFrom(c"double".as_ptr()), &raw mut expected);
        EncodeDouble(3.1415, &raw mut expected);
        EncodeString8(SpanFrom(c"int".as_ptr()), &raw mut expected);
        EncodeInt32(1, &raw mut expected);
        EncodeString8(SpanFrom(c"negative int".as_ptr()), &raw mut expected);
        EncodeInt32(-1, &raw mut expected);
        EncodeString8(SpanFrom(c"bool".as_ptr()), &raw mut expected);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut expected, &mut ((7 << 5) | 21));
        EncodeString8(SpanFrom(c"null".as_ptr()), &raw mut expected);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut expected, &mut ((7 << 5) | 22));
        EncodeString8(SpanFrom(c"array".as_ptr()), &raw mut expected);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut expected, &mut 0xd8);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut expected, &mut 0x18);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut expected, &mut 0x5a);
        // the length is 5 bytes (that's up to end indef length array below).
        let mut range_2 = array_u8_4 { __elems_: [0, 0, 0, 5] };
        for ch in rt::values(array_u8_4::begin(&raw mut range_2).__i_, array_u8_4::end(&raw mut range_2).__i_) {
            vector_u8::__Cr_push_back_u8_ref_b487e(&raw mut expected, &raw const ch);
        }
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut expected, &mut 0x9f);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut expected, &mut 1);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut expected, &mut 2);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut expected, &mut 3);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut expected, &mut 0xff);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut expected, &mut 0xff);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(status.ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        767,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"status.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, ElementsAreArrayMatcher_u8);
                rt::temp!(t_5, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8(t_5.p(), {
                    ElementsAreArray_vector_u8(t_6.p(), &raw const expected);
                    t_6.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_u8::call_vector_u8(
                    &raw mut gtest_ar,
                    t_5.live(),
                    c"encoded".as_ptr(),
                    &raw const encoded,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        768,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // And now we roundtrip, decoding the message we just encoded.
        let mut decoded = rt::room!(string);
        string::ctor(&raw mut decoded);
        let _decoded = rt::guard(&raw mut decoded);
        let mut json_encoder = NewJSONEncoder(&raw mut decoded, &raw mut status);
        let _json_encoder = rt::guard(&raw mut json_encoder);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut encoded), json_encoder.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_11, Matcher_Status);
                rt::temp!(t_10, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_10.p(), {
                    StatusIsOk(t_11.p());
                    t_11.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_10.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        775,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_string(
                &raw mut gtest_ar,
                c"json".as_ptr(),
                c"decoded".as_ptr(),
                &raw const json,
                &raw const decoded,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        776,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
    }
}

pub static JsonCborRoundtrip_EncodingDecoding_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonCborRoundtrip_EncodingDecoding_Test_test_info_() {
    *JsonCborRoundtrip_EncodingDecoding_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1aa8);
        string::ctor_0(t_1.p(), c"JsonCborRoundtrip".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EncodingDecoding".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    711,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                711,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                711,
            ),
            unique_ptr_1aa8::release({
                *t_4.p() = make_unique_0827();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonCborRoundtrip_EncodingDecoding_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonCborRoundtrip_MoreRoundtripExamples_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonCborRoundtrip_MoreRoundtripExamples_Test_vtable {
    pub destroy: unsafe fn(*mut JsonCborRoundtrip_MoreRoundtripExamples_Test),
    pub delete: unsafe fn(*mut JsonCborRoundtrip_MoreRoundtripExamples_Test),
    pub SetUp: unsafe fn(*mut JsonCborRoundtrip_MoreRoundtripExamples_Test),
    pub TearDown: unsafe fn(*mut JsonCborRoundtrip_MoreRoundtripExamples_Test),
    pub TestBody: unsafe fn(*mut JsonCborRoundtrip_MoreRoundtripExamples_Test),
    pub Setup: unsafe fn(*mut JsonCborRoundtrip_MoreRoundtripExamples_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonCborRoundtrip_MoreRoundtripExamples_Test_VTABLE: rt::Const<(
    rt::VTable<JsonCborRoundtrip_MoreRoundtripExamples_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonCborRoundtrip_MoreRoundtripExamples_Test_vtable {
        destroy: JsonCborRoundtrip_MoreRoundtripExamples_Test::dtor,
        delete: |p0| unsafe {
            JsonCborRoundtrip_MoreRoundtripExamples_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonCborRoundtrip_MoreRoundtripExamples_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonCborRoundtrip_MoreRoundtripExamples_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const JsonCborRoundtrip_MoreRoundtripExamples_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut examples = rt::room!(vector_string);
        {
            rt::temp!(t_1, [string; 2]);
            let a_2 = t_1.p() as *mut string;
            string::ctor_0(a_2, c"{\"foo\":{\"bar\":1},\"baz\":2}".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(1), c"{\"foo\":[1,2,3],\"baz\":2}".as_ptr(), rt::zeroed!(allocator_i8));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut examples,
                initializer_list_string { __begin_: t_1.live() as *const string, __size_: 2 },
            );
        }
        let _examples = rt::guard(&raw mut examples);
        for json in rt::each(
            vector_string::__Cr_begin_03773(&raw mut examples).__i_,
            vector_string::__Cr_end_a9b74(&raw mut examples).__i_,
        ) {
            let mut gtest_trace_785 = rt::room!(ScopedTrace);
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                ScopedTrace::ctor_string_ref(
                    &raw mut gtest_trace_785,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                    785,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_3.p(),
                            {
                                string::ctor_0(t_4.p(), c"example: ".as_ptr(), rt::zeroed!(allocator_i8));
                                t_4.live()
                            },
                            json,
                        );
                        t_3.live()
                    },
                );
            }
            let _gtest_trace_785 = rt::guard(&raw mut gtest_trace_785);
            let mut encoded = vector_u8::new();
            let _encoded = rt::guard(&raw mut encoded);
            let mut status = Status::new();
            let mut encoder = NewCBOREncoder(&raw mut encoded, &raw mut status);
            let _encoder = rt::guard(&raw mut encoder);
            let ascii_in = SpanFrom_string_ref(json);
            ParseJSON(ascii_in, encoder.get());
            let mut decoded = rt::room!(string);
            string::ctor(&raw mut decoded);
            let _decoded = rt::guard(&raw mut decoded);
            let mut json_writer = NewJSONEncoder(&raw mut decoded, &raw mut status);
            let _json_writer = rt::guard(&raw mut json_writer);
            ParseCBOR(
                span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut encoded),
                json_writer.get(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_6, Matcher_Status);
                    rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Status);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_5.p(), {
                        StatusIsOk(t_6.p());
                        t_6.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                        &raw mut gtest_ar,
                        t_5.live(),
                        c"status".as_ptr(),
                        &raw const status,
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            795,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_string_string(
                    &raw mut gtest_ar,
                    c"json".as_ptr(),
                    c"decoded".as_ptr(),
                    json,
                    &raw const decoded,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            796,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
    }
}

pub static JsonCborRoundtrip_MoreRoundtripExamples_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonCborRoundtrip_MoreRoundtripExamples_Test_test_info_() {
    *JsonCborRoundtrip_MoreRoundtripExamples_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e170);
        string::ctor_0(t_1.p(), c"JsonCborRoundtrip".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoreRoundtripExamples".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    779,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                779,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                779,
            ),
            unique_ptr_e170::release({
                *t_4.p() = make_unique_1914();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonCborRoundtrip_MoreRoundtripExamples_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test_vtable {
    pub destroy: unsafe fn(*mut JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test),
    pub delete: unsafe fn(*mut JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test),
    pub SetUp: unsafe fn(*mut JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test),
    pub TearDown: unsafe fn(*mut JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test),
    pub TestBody: unsafe fn(*mut JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test),
    pub Setup: unsafe fn(
        *mut JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test_VTABLE: rt::Const<(
    rt::VTable<JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test_vtable {
        destroy: JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test::dtor,
        delete: |p0| unsafe {
            JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The ParserHandler::HandleBinary is a special case: The JSON parser
        // will never call this method, because JSON does not natively support the
        // binary type. So, we can't fully roundtrip. However, the other direction
        // works: binary will be rendered in JSON, as a base64 string. So, we make
        // calls to the encoder directly here, to construct a message, and one of
        // these calls is ::HandleBinary, to which we pass a "binary" string
        // containing "Hello, world.".
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut status = Status::new();
        let mut encoder = NewCBOREncoder(&raw mut encoded, &raw mut status);
        let _encoder = rt::guard(&raw mut encoder);
        let this_1 = encoder.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleMapBegin)(this_1);
        // Emit a key.
        let mut key = rt::room!(__Cr_vector_u16_afb8d);
        __Cr_vector_u16_afb8d::ctor_initializer_list_u16(
            &raw mut key,
            initializer_list_u16 {
                __begin_: &[b'f' as u16, b'o' as u16, b'o' as u16] as *const [u16; 3] as *const u16,
                __size_: 3,
            },
        );
        let _key = rt::guard(&raw mut key);
        let this_2 = encoder.op_arrow();
        ((**(this_2 as *const *const ParserHandler_vtable)).HandleString16)(
            this_2,
            SpanFrom_vector_u16_void(&raw const key),
        );
        // Emit the binary payload, an arbitrary array of bytes that happens to
        // be the ascii message "Hello, world.".
        {
            let mut t_5 = rt::room!([u8; 13]);
            rt::temp!(t_4, vector_u8);
            let this_3 = encoder.op_arrow();
            ((**(this_3 as *const *const ParserHandler_vtable)).HandleBinary)(
                this_3,
                SpanFrom_vector_u8_void({
                    vector_u8::ctor_initializer_list_u8(
                        t_4.p(),
                        initializer_list_u8 {
                            __begin_: {
                                t_5 = [b'H', b'e', b'l', b'l', b'o', b',', b' ', b'w', b'o', b'r', b'l', b'd', b'.'];
                                &raw const t_5
                            } as *const u8,
                            __size_: 13,
                        },
                    );
                    t_4.live()
                }),
            );
        }
        let this_6 = encoder.op_arrow();
        ((**(this_6 as *const *const ParserHandler_vtable)).HandleMapEnd)(this_6);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, Matcher_Status);
                rt::temp!(t_7, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_7.p(), {
                    StatusIsOk(t_8.p());
                    t_8.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_7.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        820,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        // Now drive the json writer via the CBOR decoder.
        let mut decoded = rt::room!(string);
        string::ctor(&raw mut decoded);
        let _decoded = rt::guard(&raw mut decoded);
        let mut json_writer = NewJSONEncoder(&raw mut decoded, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(SpanFrom_vector_u8_void(&raw const encoded), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_13, Matcher_Status);
                rt::temp!(t_12, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_12.p(), {
                    StatusIsOk(t_13.p());
                    t_13.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_12.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        827,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_19b58(
                &raw mut gtest_ar,
                c"\"{\\\"foo\\\":\\\"SGVsbG8sIHdvcmxkLg==\\\"}\"".as_ptr(),
                c"decoded".as_ptr(),
                c"{\"foo\":\"SGVsbG8sIHdvcmxkLg==\"}".as_ptr() as *const [i8; 31],
                &raw const decoded,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        829,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test_test_info_() {
    *JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_52bd_73f1425ec8b452bd);
        string::ctor_0(t_1.p(), c"JSONToCBOREncoderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HelloWorldBinary_WithTripToJson".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    800,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                800,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                800,
            ),
            __Cr_unique_ptr_52bd_73f1425ec8b452bd::release({
                *t_4.p() = make_unique_bdc5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSONToCBOREncoderTest_HelloWorldBinary_WithTripToJson_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_ParseEmptyCBORMessage_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_ParseEmptyCBORMessage_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_ParseEmptyCBORMessage_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_ParseEmptyCBORMessage_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_ParseEmptyCBORMessage_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_ParseEmptyCBORMessage_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_ParseEmptyCBORMessage_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_ParseEmptyCBORMessage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_ParseEmptyCBORMessage_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_ParseEmptyCBORMessage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_ParseEmptyCBORMessage_Test_vtable {
        destroy: ParseCBORTest_ParseEmptyCBORMessage_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_ParseEmptyCBORMessage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_ParseEmptyCBORMessage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_ParseEmptyCBORMessage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_ParseEmptyCBORMessage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // An envelope starting with 0xd8, 0x5a, with the byte length
        // of 2, containing a map that's empty (0xbf for map
        // start, and 0xff for map end).
        let mut in_ = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut in_,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 2, 0xbf, 0xff] as *const [u8; 8] as *const u8,
                __size_: 8,
            },
        );
        let _in = rt::guard(&raw mut in_);
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut in_), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        846,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_5f47a(
                &raw mut gtest_ar,
                c"\"{}\"".as_ptr(),
                c"out".as_ptr(),
                c"{}".as_ptr() as *const [i8; 3],
                &raw const out,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        847,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static ParseCBORTest_ParseEmptyCBORMessage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_ParseEmptyCBORMessage_Test_test_info_() {
    *ParseCBORTest_ParseEmptyCBORMessage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2325);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParseEmptyCBORMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    836,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                836,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                836,
            ),
            unique_ptr_2325::release({
                *t_4.p() = __Cr_make_unique_a039_712_0a039();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_ParseEmptyCBORMessage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_ParseCBORHelloWorld_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_ParseCBORHelloWorld_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_ParseCBORHelloWorld_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_ParseCBORHelloWorld_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_ParseCBORHelloWorld_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_ParseCBORHelloWorld_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_ParseCBORHelloWorld_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_ParseCBORHelloWorld_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_ParseCBORHelloWorld_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_ParseCBORHelloWorld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_ParseCBORHelloWorld_Test_vtable {
        destroy: ParseCBORTest_ParseCBORHelloWorld_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_ParseCBORHelloWorld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_ParseCBORHelloWorld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_ParseCBORHelloWorld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_ParseCBORHelloWorld_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 27;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen] as *const [u8; 6] as *const u8,
                __size_: 6,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut 0xbf);
        EncodeString8(SpanFrom(c"msg".as_ptr()), &raw mut bytes);
        // Now write the value, the familiar "Hello, 🌎." where the globe is expressed
        // as two utf16 chars.
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut ((2 << 5) | 20));
        let mut range_1 = array_u8_20 {
            __elems_: [b'H', 0, b'e', 0, b'l', 0, b'l', 0, b'o', 0, b',', 0, b' ', 0, 0x3c, 0xd8, 0x0e, 0xdf, b'.', 0],
        };
        for ch in rt::values(array_u8_20::begin(&raw mut range_1).__i_, array_u8_20::end(&raw mut range_1).__i_) {
            vector_u8::__Cr_push_back_u8_ref_b487e(&raw mut bytes, &raw const ch);
        }
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut 0xff);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        863,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIsOk(t_5.p());
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        870,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_19b58(
                &raw mut gtest_ar,
                c"\"{\\\"msg\\\":\\\"Hello, \\\\ud83c\\\\udf0e.\\\"}\"".as_ptr(),
                c"out".as_ptr(),
                c"{\"msg\":\"Hello, \\ud83c\\udf0e.\"}".as_ptr() as *const [i8; 31],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        871,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_ParseCBORHelloWorld_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_ParseCBORHelloWorld_Test_test_info_() {
    *ParseCBORTest_ParseCBORHelloWorld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_078f);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParseCBORHelloWorld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    850,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                850,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                850,
            ),
            unique_ptr_078f::release({
                *t_4.p() = make_unique_88e3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_ParseCBORHelloWorld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_UTF8IsSupportedInKeys_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_UTF8IsSupportedInKeys_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_UTF8IsSupportedInKeys_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_UTF8IsSupportedInKeys_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_UTF8IsSupportedInKeys_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_UTF8IsSupportedInKeys_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_UTF8IsSupportedInKeys_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_UTF8IsSupportedInKeys_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_UTF8IsSupportedInKeys_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_UTF8IsSupportedInKeys_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_UTF8IsSupportedInKeys_Test_vtable {
        destroy: ParseCBORTest_UTF8IsSupportedInKeys_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_UTF8IsSupportedInKeys_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_UTF8IsSupportedInKeys_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_UTF8IsSupportedInKeys_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_UTF8IsSupportedInKeys_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 11;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen] as *const [u8; 6] as *const u8,
                __size_: 6,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut EncodeIndefiniteLengthMapStart());
        // Two UTF16 chars.
        EncodeString8(SpanFrom(c"🌎".as_ptr()), &raw mut bytes);
        // Can be encoded as a single UTF16 char.
        EncodeString8(SpanFrom(c"☾".as_ptr()), &raw mut bytes);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut EncodeStop());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        884,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIsOk(t_5.p());
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        891,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_c0319(
                &raw mut gtest_ar,
                c"\"{\\\"\\\\ud83c\\\\udf0e\\\":\\\"\\\\u263e\\\"}\"".as_ptr(),
                c"out".as_ptr(),
                c"{\"\\ud83c\\udf0e\":\"\\u263e\"}".as_ptr() as *const [i8; 26],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        892,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_UTF8IsSupportedInKeys_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_UTF8IsSupportedInKeys_Test_test_info_() {
    *ParseCBORTest_UTF8IsSupportedInKeys_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ed2);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UTF8IsSupportedInKeys".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    874,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                874,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                874,
            ),
            unique_ptr_9ed2::release({
                *t_4.p() = make_unique_865a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_UTF8IsSupportedInKeys_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_NoInputError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_NoInputError_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_NoInputError_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_NoInputError_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_NoInputError_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_NoInputError_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_NoInputError_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_NoInputError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_NoInputError_Test_VTABLE: rt::Const<(rt::VTable<ParseCBORTest_NoInputError_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParseCBORTest_NoInputError_Test_vtable {
            destroy: ParseCBORTest_NoInputError_Test::dtor,
            delete: |p0| unsafe {
                ParseCBORTest_NoInputError_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ParseCBORTest_NoInputError_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ParseCBORTest_NoInputError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_NoInputError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut in_ = vector_u8::new();
        let _in = rt::guard(&raw mut in_);
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut in_), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 0);
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        902,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        903,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static ParseCBORTest_NoInputError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_NoInputError_Test_test_info_() {
    *ParseCBORTest_NoInputError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ea9);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoInputError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    895,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                895,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                895,
            ),
            unique_ptr_7ea9::release({
                *t_4.p() = make_unique_1f4c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_NoInputError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_UnexpectedEofExpectedValueError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_UnexpectedEofExpectedValueError_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_UnexpectedEofExpectedValueError_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_UnexpectedEofExpectedValueError_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_UnexpectedEofExpectedValueError_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_UnexpectedEofExpectedValueError_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_UnexpectedEofExpectedValueError_Test),
    pub Setup:
        unsafe fn(*mut ParseCBORTest_UnexpectedEofExpectedValueError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_UnexpectedEofExpectedValueError_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_UnexpectedEofExpectedValueError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_UnexpectedEofExpectedValueError_Test_vtable {
        destroy: ParseCBORTest_UnexpectedEofExpectedValueError_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_UnexpectedEofExpectedValueError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_UnexpectedEofExpectedValueError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_UnexpectedEofExpectedValueError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const ParseCBORTest_UnexpectedEofExpectedValueError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 5;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen, 0xbf] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        // A key; so value would be next.
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut bytes);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        912,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::CBOR_UNEXPECTED_EOF_EXPECTED_VALUE, vector_u8::size(&raw const bytes));
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        919,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        920,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_UnexpectedEofExpectedValueError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_UnexpectedEofExpectedValueError_Test_test_info_() {
    *ParseCBORTest_UnexpectedEofExpectedValueError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5b9b_e5b9b);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnexpectedEofExpectedValueError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    906,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                906,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                906,
            ),
            __Cr_unique_ptr_5b9b_e5b9b::release({
                *t_4.p() = make_unique_586f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_UnexpectedEofExpectedValueError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_UnexpectedEofInArrayError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_UnexpectedEofInArrayError_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_UnexpectedEofInArrayError_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_UnexpectedEofInArrayError_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_UnexpectedEofInArrayError_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_UnexpectedEofInArrayError_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_UnexpectedEofInArrayError_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_UnexpectedEofInArrayError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_UnexpectedEofInArrayError_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_UnexpectedEofInArrayError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_UnexpectedEofInArrayError_Test_vtable {
        destroy: ParseCBORTest_UnexpectedEofInArrayError_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_UnexpectedEofInArrayError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_UnexpectedEofInArrayError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_UnexpectedEofInArrayError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const ParseCBORTest_UnexpectedEofInArrayError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 8;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen, 0xbf] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        // A key; so value would be next.
        EncodeString8(SpanFrom(c"array".as_ptr()), &raw mut bytes);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut 0x9f);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        930,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::CBOR_UNEXPECTED_EOF_IN_ARRAY, vector_u8::size(&raw const bytes));
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        937,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        938,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_UnexpectedEofInArrayError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_UnexpectedEofInArrayError_Test_test_info_() {
    *ParseCBORTest_UnexpectedEofInArrayError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e43b);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnexpectedEofInArrayError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    923,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                923,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                923,
            ),
            unique_ptr_e43b::release({
                *t_4.p() = make_unique_daf5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_UnexpectedEofInArrayError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_UnexpectedEofInMapError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_UnexpectedEofInMapError_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_UnexpectedEofInMapError_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_UnexpectedEofInMapError_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_UnexpectedEofInMapError_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_UnexpectedEofInMapError_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_UnexpectedEofInMapError_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_UnexpectedEofInMapError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_UnexpectedEofInMapError_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_UnexpectedEofInMapError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_UnexpectedEofInMapError_Test_vtable {
        destroy: ParseCBORTest_UnexpectedEofInMapError_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_UnexpectedEofInMapError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_UnexpectedEofInMapError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_UnexpectedEofInMapError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_UnexpectedEofInMapError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 1;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen, 0xbf] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        945,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::CBOR_UNEXPECTED_EOF_IN_MAP, 7);
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        951,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        952,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_UnexpectedEofInMapError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_UnexpectedEofInMapError_Test_test_info_() {
    *ParseCBORTest_UnexpectedEofInMapError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c63);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnexpectedEofInMapError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    941,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                941,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                941,
            ),
            unique_ptr_6c63::release({
                *t_4.p() = make_unique_b1db();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_UnexpectedEofInMapError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_EnvelopeEncodingLegacy_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_EnvelopeEncodingLegacy_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_EnvelopeEncodingLegacy_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_EnvelopeEncodingLegacy_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_EnvelopeEncodingLegacy_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_EnvelopeEncodingLegacy_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_EnvelopeEncodingLegacy_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_EnvelopeEncodingLegacy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_EnvelopeEncodingLegacy_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_EnvelopeEncodingLegacy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_EnvelopeEncodingLegacy_Test_vtable {
        destroy: ParseCBORTest_EnvelopeEncodingLegacy_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_EnvelopeEncodingLegacy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_EnvelopeEncodingLegacy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_EnvelopeEncodingLegacy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_EnvelopeEncodingLegacy_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 8;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen] as *const [u8; 6] as *const u8,
                __size_: 6,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"foo".as_ptr()), &raw mut bytes);
        EncodeInt32(42, &raw mut bytes);
        vector_u8::emplace_back_u8(&raw mut bytes, &mut EncodeStop());
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        967,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_8ab22(
                &raw mut gtest_ar,
                c"out".as_ptr(),
                c"\"{\\\"foo\\\":42}\"".as_ptr(),
                &raw const out,
                c"{\"foo\":42}".as_ptr() as *const [i8; 11],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        968,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static ParseCBORTest_EnvelopeEncodingLegacy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_EnvelopeEncodingLegacy_Test_test_info_() {
    *ParseCBORTest_EnvelopeEncodingLegacy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7977);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnvelopeEncodingLegacy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    955,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                955,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                955,
            ),
            unique_ptr_7977::release({
                *t_4.p() = make_unique_5e39();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_EnvelopeEncodingLegacy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_EnvelopeEncodingBySpec_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_EnvelopeEncodingBySpec_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_EnvelopeEncodingBySpec_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_EnvelopeEncodingBySpec_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_EnvelopeEncodingBySpec_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_EnvelopeEncodingBySpec_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_EnvelopeEncodingBySpec_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_EnvelopeEncodingBySpec_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_EnvelopeEncodingBySpec_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_EnvelopeEncodingBySpec_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_EnvelopeEncodingBySpec_Test_vtable {
        destroy: ParseCBORTest_EnvelopeEncodingBySpec_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_EnvelopeEncodingBySpec_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_EnvelopeEncodingBySpec_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_EnvelopeEncodingBySpec_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_EnvelopeEncodingBySpec_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 8;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x18, 0x5a, 0, 0, 0, kPayloadLen] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"foo".as_ptr()), &raw mut bytes);
        EncodeInt32(42, &raw mut bytes);
        vector_u8::emplace_back_u8(&raw mut bytes, &mut EncodeStop());
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        984,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_8ab22(
                &raw mut gtest_ar,
                c"out".as_ptr(),
                c"\"{\\\"foo\\\":42}\"".as_ptr(),
                &raw const out,
                c"{\"foo\":42}".as_ptr() as *const [i8; 11],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        985,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static ParseCBORTest_EnvelopeEncodingBySpec_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_EnvelopeEncodingBySpec_Test_test_info_() {
    *ParseCBORTest_EnvelopeEncodingBySpec_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5d9a);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnvelopeEncodingBySpec".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    971,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                971,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                971,
            ),
            unique_ptr_5d9a::release({
                *t_4.p() = make_unique_89c3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_EnvelopeEncodingBySpec_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_NoEmptyEnvelopesAllowed_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_NoEmptyEnvelopesAllowed_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_NoEmptyEnvelopesAllowed_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_NoEmptyEnvelopesAllowed_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_NoEmptyEnvelopesAllowed_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_NoEmptyEnvelopesAllowed_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_NoEmptyEnvelopesAllowed_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_NoEmptyEnvelopesAllowed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_NoEmptyEnvelopesAllowed_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_NoEmptyEnvelopesAllowed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_NoEmptyEnvelopesAllowed_Test_vtable {
        destroy: ParseCBORTest_NoEmptyEnvelopesAllowed_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_NoEmptyEnvelopesAllowed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_NoEmptyEnvelopesAllowed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_NoEmptyEnvelopesAllowed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_NoEmptyEnvelopesAllowed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 { __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 0] as *const [u8; 6] as *const u8, __size_: 6 },
        );
        let _bytes = rt::guard(&raw mut bytes);
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE, vector_u8::size(&raw const bytes));
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        996,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        997,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static ParseCBORTest_NoEmptyEnvelopesAllowed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_NoEmptyEnvelopesAllowed_Test_test_info_() {
    *ParseCBORTest_NoEmptyEnvelopesAllowed_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb5c);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoEmptyEnvelopesAllowed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    988,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                988,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                988,
            ),
            unique_ptr_bb5c::release({
                *t_4.p() = make_unique_79ae();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_NoEmptyEnvelopesAllowed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test),
    pub Setup: unsafe fn(
        *mut ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test_vtable {
        destroy: ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The top level is a map with key "foo", and the value
        // is an envelope that contains just a number (1). We don't
        // allow numbers to be contained in an envelope though, only
        // maps and arrays.
        let kPayloadLen: u8 = 8;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen, EncodeIndefiniteLengthMapStart()] as *const [u8; 7]
                    as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        EncodeString8(SpanFrom(c"foo".as_ptr()), &raw mut bytes);
        {
            rt::large!(t_1, [i32; 6]);
            *(t_1 as *mut i32) = 0xd8;
            *(t_1 as *mut i32).add(1) = 0x5a;
            *(t_1 as *mut i32).add(2) = 0;
            *(t_1 as *mut i32).add(3) = 0;
            *(t_1 as *mut i32).add(4) = 0;
            *(t_1 as *mut i32).add(5) = 1;
            let range_1 = initializer_list_i32 { __begin_: t_1 as *const i32, __size_: 6 };
            for at_1 in rt::each(range_1.begin(), range_1.end()) {
                let mut byte = *at_1 as u8;
                vector_u8::__Cr_emplace_back_u8_ref_u8_ref_1084_a52ce(&raw mut bytes, &raw mut byte);
            }
        }
        let error_pos = vector_u8::size(&raw const bytes);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut 1);
        vector_u8::emplace_back_u8(&raw mut bytes, &mut EncodeStop());
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher_Status);
                rt::temp!(t_2, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_2.p(), {
                    StatusIs(t_3.p(), error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE, error_pos);
                    t_3.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1026,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1027,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test_test_info_() {
    *ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8508_48508);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OnlyMapsAndArraysSupportedInsideEnvelopes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1000,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1000,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1000,
            ),
            __Cr_unique_ptr_8508_48508::release({
                *t_4.p() = make_unique_3ce5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_OnlyMapsAndArraysSupportedInsideEnvelopes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_InvalidMapKeyError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_InvalidMapKeyError_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_InvalidMapKeyError_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_InvalidMapKeyError_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_InvalidMapKeyError_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_InvalidMapKeyError_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_InvalidMapKeyError_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_InvalidMapKeyError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_InvalidMapKeyError_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_InvalidMapKeyError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_InvalidMapKeyError_Test_vtable {
        destroy: ParseCBORTest_InvalidMapKeyError_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_InvalidMapKeyError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_InvalidMapKeyError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_InvalidMapKeyError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_InvalidMapKeyError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 2;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen, 0xbf, (7 << 5) | 22] as *const [u8; 8] as *const u8,
                __size_: 8,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1036,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::CBOR_INVALID_MAP_KEY, 7);
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1042,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1043,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_InvalidMapKeyError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_InvalidMapKeyError_Test_test_info_() {
    *ParseCBORTest_InvalidMapKeyError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fe11);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidMapKeyError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1030,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1030,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1030,
            ),
            unique_ptr_fe11::release({
                *t_4.p() = make_unique_b7bc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_InvalidMapKeyError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn MakeNestedCBOR(ret: *mut vector_u8, depth: i32) {
    *ret = vector_u8::new();
    let _bytes = rt::guard(ret);
    let mut envelopes = vector_EnvelopeEncoder::new();
    let _envelopes = rt::guard(&raw mut envelopes);
    for _ in 0..depth {
        vector_EnvelopeEncoder::emplace_back(&raw mut envelopes);
        EnvelopeEncoder::EncodeStart(vector_EnvelopeEncoder::back(&raw mut envelopes), ret);
        vector_u8::__Cr_push_back_u8_ref_069f1(ret, &mut 0xbf);
        EncodeString8(SpanFrom(c"key".as_ptr()), ret);
    }
    EncodeString8(SpanFrom(c"innermost_value".as_ptr()), ret);
    for _ in 0..depth {
        vector_u8::__Cr_push_back_u8_ref_069f1(ret, &mut 0xff);
        EnvelopeEncoder::EncodeStop(vector_EnvelopeEncoder::back(&raw mut envelopes), ret);
        vector_EnvelopeEncoder::pop_back(&raw mut envelopes);
    }
    _bytes.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_StackLimitExceededError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_StackLimitExceededError_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_StackLimitExceededError_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_StackLimitExceededError_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_StackLimitExceededError_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_StackLimitExceededError_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_StackLimitExceededError_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_StackLimitExceededError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_StackLimitExceededError_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_StackLimitExceededError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_StackLimitExceededError_Test_vtable {
        destroy: ParseCBORTest_StackLimitExceededError_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_StackLimitExceededError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_StackLimitExceededError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_StackLimitExceededError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_StackLimitExceededError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut bytes = rt::room!(vector_u8);
            MakeNestedCBOR(&raw mut bytes, 3);
            let _bytes = rt::guard(&raw mut bytes);
            let mut out = rt::room!(string);
            string::ctor(&raw mut out);
            let _out = rt::guard(&raw mut out);
            let mut status = Status::new();
            let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
            let _json_writer = rt::guard(&raw mut json_writer);
            ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_2, Matcher_Status);
                    rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                        StatusIsOk(t_2.p());
                        t_2.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                        &raw mut gtest_ar,
                        t_1.live(),
                        c"status".as_ptr(),
                        &raw const status,
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_5, AssertHelper);
                        Message::ctor(t_3.p());
                        let a_4 = t_3.live() as *const Message;
                        AssertHelper::ctor(
                            t_5.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1072,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_1bcac(
                    &raw mut gtest_ar,
                    c"\"{\\\"key\\\":{\\\"key\\\":{\\\"key\\\":\\\"innermost_value\\\"}}}\"".as_ptr(),
                    c"out".as_ptr(),
                    c"{\"key\":{\"key\":{\"key\":\"innermost_value\"}}}".as_ptr() as *const [i8; 42],
                    &raw const out,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_6, Message);
                        rt::temp!(t_8, AssertHelper);
                        Message::ctor(t_6.p());
                        let a_7 = t_6.live() as *const Message;
                        AssertHelper::ctor(
                            t_8.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1073,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_8.live(), a_7);
                    }
                }
            }
        }
        {
            let mut bytes = rt::room!(vector_u8);
            MakeNestedCBOR(&raw mut bytes, 300);
            let _bytes_2 = rt::guard(&raw mut bytes);
            let mut out = rt::room!(string);
            string::ctor(&raw mut out);
            let _out_2 = rt::guard(&raw mut out);
            let mut status = Status::new();
            let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
            let _json_writer_2 = rt::guard(&raw mut json_writer);
            ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_10, Matcher_Status);
                    rt::temp!(t_9, PredicateFormatterFromMatcher_Matcher_Status);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_9.p(), {
                        StatusIsOk(t_10.p());
                        t_10.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                        &raw mut gtest_ar,
                        t_9.live(),
                        c"status".as_ptr(),
                        &raw const status,
                    );
                }
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1082,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
        }
        // We just want to know the length of one opening map so we can compute
        // where the error is encountered. So we look at a small example and find
        // the second envelope start.
        let mut small_example = rt::room!(vector_u8);
        MakeNestedCBOR(&raw mut small_example, 3);
        let _small_example = rt::guard(&raw mut small_example);
        let mut opening_segment_size: usize = 1;
        while opening_segment_size < vector_u8::size(&raw const small_example)
            && *vector_u8::op_index(&raw mut small_example, opening_segment_size) != 0xd8
        {
            opening_segment_size = opening_segment_size.wrapping_add(1);
        }
        {
            let mut bytes = rt::room!(vector_u8);
            MakeNestedCBOR(&raw mut bytes, 301);
            let _bytes_3 = rt::guard(&raw mut bytes);
            let mut out = rt::room!(string);
            string::ctor(&raw mut out);
            let _out_3 = rt::guard(&raw mut out);
            let mut status = Status::new();
            let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
            let _json_writer_3 = rt::guard(&raw mut json_writer);
            ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_15, Matcher_Status);
                    rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Status);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_14.p(), {
                        StatusIs(t_15.p(), error::CBOR_STACK_LIMIT_EXCEEDED, opening_segment_size.wrapping_mul(301));
                        t_15.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                        &raw mut gtest_ar,
                        t_14.live(),
                        c"status".as_ptr(),
                        &raw const status,
                    );
                }
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1102,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
        }
        {
            let mut bytes = rt::room!(vector_u8);
            MakeNestedCBOR(&raw mut bytes, 320);
            let _bytes_4 = rt::guard(&raw mut bytes);
            let mut out = rt::room!(string);
            string::ctor(&raw mut out);
            let _out_4 = rt::guard(&raw mut out);
            let mut status = Status::new();
            let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
            let _json_writer_4 = rt::guard(&raw mut json_writer);
            ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_20, Matcher_Status);
                    rt::temp!(t_19, PredicateFormatterFromMatcher_Matcher_Status);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_19.p(), {
                        StatusIs(t_20.p(), error::CBOR_STACK_LIMIT_EXCEEDED, opening_segment_size.wrapping_mul(301));
                        t_20.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                        &raw mut gtest_ar,
                        t_19.live(),
                        c"status".as_ptr(),
                        &raw const status,
                    );
                }
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1112,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                }
            }
        }
    }
}

pub static ParseCBORTest_StackLimitExceededError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_StackLimitExceededError_Test_test_info_() {
    *ParseCBORTest_StackLimitExceededError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_372e_e372e);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackLimitExceededError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1064,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1064,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1064,
            ),
            __Cr_unique_ptr_372e_e372e::release({
                *t_4.p() = make_unique_f388();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_StackLimitExceededError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_UnsupportedValueError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_UnsupportedValueError_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_UnsupportedValueError_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_UnsupportedValueError_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_UnsupportedValueError_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_UnsupportedValueError_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_UnsupportedValueError_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_UnsupportedValueError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_UnsupportedValueError_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_UnsupportedValueError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_UnsupportedValueError_Test_vtable {
        destroy: ParseCBORTest_UnsupportedValueError_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_UnsupportedValueError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_UnsupportedValueError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_UnsupportedValueError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_UnsupportedValueError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 6;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen, 0xbf] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut bytes);
        let error_pos = vector_u8::size(&raw const bytes);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut ((6 << 5) | 5));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::CBOR_UNSUPPORTED_VALUE, error_pos);
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_UnsupportedValueError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_UnsupportedValueError_Test_test_info_() {
    *ParseCBORTest_UnsupportedValueError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0df6);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnsupportedValueError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1116,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1116,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1116,
            ),
            unique_ptr_0df6::release({
                *t_4.p() = make_unique_adbf();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_UnsupportedValueError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_InvalidString16Error_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_InvalidString16Error_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_InvalidString16Error_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_InvalidString16Error_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_InvalidString16Error_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_InvalidString16Error_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_InvalidString16Error_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_InvalidString16Error_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_InvalidString16Error_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_InvalidString16Error_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_InvalidString16Error_Test_vtable {
        destroy: ParseCBORTest_InvalidString16Error_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_InvalidString16Error_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_InvalidString16Error_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_InvalidString16Error_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_InvalidString16Error_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 11;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen, 0xbf] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut bytes);
        let error_pos = vector_u8::size(&raw const bytes);
        // a BYTE_STRING of length 5 as value; since we interpret these as string16,
        // it's going to be invalid as each character would need two bytes, but
        // 5 isn't divisible by 2.
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut ((2 << 5) | 5));
        for _ in 0..5i32 {
            vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut b' ');
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::CBOR_INVALID_STRING16, error_pos);
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_InvalidString16Error_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_InvalidString16Error_Test_test_info_() {
    *ParseCBORTest_InvalidString16Error_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_49bc);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidString16Error".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1134,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1134,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1134,
            ),
            unique_ptr_49bc::release({
                *t_4.p() = make_unique_1ce9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_InvalidString16Error_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_InvalidString8Error_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_InvalidString8Error_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_InvalidString8Error_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_InvalidString8Error_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_InvalidString8Error_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_InvalidString8Error_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_InvalidString8Error_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_InvalidString8Error_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_InvalidString8Error_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_InvalidString8Error_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_InvalidString8Error_Test_vtable {
        destroy: ParseCBORTest_InvalidString8Error_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_InvalidString8Error_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_InvalidString8Error_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_InvalidString8Error_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_InvalidString8Error_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 6;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen, 0xbf] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut bytes);
        let error_pos = vector_u8::size(&raw const bytes);
        // a STRING of length 5 as value, but we're at the end of the bytes array
        // so it can't be decoded successfully.
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut ((3 << 5) | 5));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::CBOR_INVALID_STRING8, error_pos);
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_InvalidString8Error_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_InvalidString8Error_Test_test_info_() {
    *ParseCBORTest_InvalidString8Error_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_936c);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidString8Error".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1156,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1156,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1156,
            ),
            unique_ptr_936c::release({
                *t_4.p() = make_unique_ba28();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_InvalidString8Error_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_InvalidBinaryError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_InvalidBinaryError_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_InvalidBinaryError_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_InvalidBinaryError_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_InvalidBinaryError_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_InvalidBinaryError_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_InvalidBinaryError_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_InvalidBinaryError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_InvalidBinaryError_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_InvalidBinaryError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_InvalidBinaryError_Test_vtable {
        destroy: ParseCBORTest_InvalidBinaryError_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_InvalidBinaryError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_InvalidBinaryError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_InvalidBinaryError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_InvalidBinaryError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 9;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen, 0xbf] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut bytes);
        let error_pos = vector_u8::size(&raw const bytes);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut ((6 << 5) | 22));
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut ((2 << 5) | 10));
        // Just two garbage bytes, not enough for the binary.
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut 0x31);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut 0x23);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::CBOR_INVALID_BINARY, error_pos);
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_InvalidBinaryError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_InvalidBinaryError_Test_test_info_() {
    *ParseCBORTest_InvalidBinaryError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8a62_98a62);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidBinaryError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1175,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1175,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1175,
            ),
            __Cr_unique_ptr_8a62_98a62::release({
                *t_4.p() = make_unique_e7e0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_InvalidBinaryError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_InvalidDoubleError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_InvalidDoubleError_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_InvalidDoubleError_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_InvalidDoubleError_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_InvalidDoubleError_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_InvalidDoubleError_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_InvalidDoubleError_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_InvalidDoubleError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_InvalidDoubleError_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_InvalidDoubleError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_InvalidDoubleError_Test_vtable {
        destroy: ParseCBORTest_InvalidDoubleError_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_InvalidDoubleError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_InvalidDoubleError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_InvalidDoubleError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_InvalidDoubleError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 8;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen, 0xbf] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut bytes);
        let error_pos = vector_u8::size(&raw const bytes);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut ((7 << 5) | 27));
        // Just two garbage bytes, not enough to represent an actual double.
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut 0x31);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut 0x23);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::CBOR_INVALID_DOUBLE, error_pos);
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_InvalidDoubleError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_InvalidDoubleError_Test_test_info_() {
    *ParseCBORTest_InvalidDoubleError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_843b);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidDoubleError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1196,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1196,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1196,
            ),
            unique_ptr_843b::release({
                *t_4.p() = make_unique_368d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_InvalidDoubleError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_InvalidSignedError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_InvalidSignedError_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_InvalidSignedError_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_InvalidSignedError_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_InvalidSignedError_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_InvalidSignedError_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_InvalidSignedError_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_InvalidSignedError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_InvalidSignedError_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_InvalidSignedError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_InvalidSignedError_Test_vtable {
        destroy: ParseCBORTest_InvalidSignedError_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_InvalidSignedError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_InvalidSignedError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_InvalidSignedError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_InvalidSignedError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 14;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen, 0xbf] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut bytes);
        let error_pos = vector_u8::size(&raw const bytes);
        // uint64_t max is a perfectly fine value to encode as CBOR unsigned,
        // but we don't support this since we only cover the int32_t range.
        WriteTokenStart(major_type::UNSIGNED, usize::MAX, &raw mut bytes);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::CBOR_INVALID_INT32, error_pos);
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_InvalidSignedError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_InvalidSignedError_Test_test_info_() {
    *ParseCBORTest_InvalidSignedError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_053a);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidSignedError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1216,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1216,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1216,
            ),
            unique_ptr_053a::release({
                *t_4.p() = make_unique_b853();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_InvalidSignedError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_TrailingJunk_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_TrailingJunk_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_TrailingJunk_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_TrailingJunk_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_TrailingJunk_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_TrailingJunk_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_TrailingJunk_Test),
    pub Setup: unsafe fn(*mut ParseCBORTest_TrailingJunk_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_TrailingJunk_Test_VTABLE: rt::Const<(rt::VTable<ParseCBORTest_TrailingJunk_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParseCBORTest_TrailingJunk_Test_vtable {
            destroy: ParseCBORTest_TrailingJunk_Test::dtor,
            delete: |p0| unsafe {
                ParseCBORTest_TrailingJunk_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ParseCBORTest_TrailingJunk_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ParseCBORTest_TrailingJunk_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ParseCBORTest_TrailingJunk_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 12;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen, 0xbf] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut bytes);
        EncodeString8(SpanFrom(c"value".as_ptr()), &raw mut bytes);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut 0xff);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - 6".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let error_pos = vector_u8::size(&raw const bytes);
        // Now write some trailing junk after the message.
        EncodeString8(SpanFrom(c"trailing junk".as_ptr()), &raw mut bytes);
        WriteTokenStart(major_type::UNSIGNED, usize::MAX, &raw mut bytes);
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::CBOR_TRAILING_JUNK, error_pos);
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_TrailingJunk_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_TrailingJunk_Test_test_info_() {
    *ParseCBORTest_TrailingJunk_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_990d);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TrailingJunk".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1236,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1236,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1236,
            ),
            unique_ptr_990d::release({
                *t_4.p() = make_unique_3a98();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_TrailingJunk_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_EnvelopeContentsLengthMismatch_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTest_EnvelopeContentsLengthMismatch_Test_vtable {
    pub destroy: unsafe fn(*mut ParseCBORTest_EnvelopeContentsLengthMismatch_Test),
    pub delete: unsafe fn(*mut ParseCBORTest_EnvelopeContentsLengthMismatch_Test),
    pub SetUp: unsafe fn(*mut ParseCBORTest_EnvelopeContentsLengthMismatch_Test),
    pub TearDown: unsafe fn(*mut ParseCBORTest_EnvelopeContentsLengthMismatch_Test),
    pub TestBody: unsafe fn(*mut ParseCBORTest_EnvelopeContentsLengthMismatch_Test),
    pub Setup:
        unsafe fn(*mut ParseCBORTest_EnvelopeContentsLengthMismatch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseCBORTest_EnvelopeContentsLengthMismatch_Test_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTest_EnvelopeContentsLengthMismatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseCBORTest_EnvelopeContentsLengthMismatch_Test_vtable {
        destroy: ParseCBORTest_EnvelopeContentsLengthMismatch_Test::dtor,
        delete: |p0| unsafe {
            ParseCBORTest_EnvelopeContentsLengthMismatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseCBORTest_EnvelopeContentsLengthMismatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseCBORTest_EnvelopeContentsLengthMismatch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const ParseCBORTest_EnvelopeContentsLengthMismatch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPartialPayloadLen: u8 = 5;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPartialPayloadLen, 0xbf] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut bytes);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u8(
                &raw mut gtest_ar,
                c"bytes.size() - 6".as_ptr(),
                c"kPartialPayloadLen".as_ptr(),
                &vector_u8::size(&raw const bytes).wrapping_sub(6),
                &raw const kPartialPayloadLen,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        EncodeString8(SpanFrom(c"value".as_ptr()), &raw mut bytes);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut 0xff);
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut bytes), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, vector_u8::size(&raw const bytes));
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1277,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_ea507(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static ParseCBORTest_EnvelopeContentsLengthMismatch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseCBORTest_EnvelopeContentsLengthMismatch_Test_test_info_() {
    *ParseCBORTest_EnvelopeContentsLengthMismatch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_69ab);
        string::ctor_0(t_1.p(), c"ParseCBORTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnvelopeContentsLengthMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1258,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1258,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1258,
            ),
            unique_ptr_69ab::release({
                *t_4.p() = make_unique_fff2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseCBORTest_EnvelopeContentsLengthMismatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTest_EnvelopeStartLegacy_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTest_EnvelopeStartLegacy_Test_vtable {
    pub destroy: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartLegacy_Test),
    pub delete: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartLegacy_Test),
    pub SetUp: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartLegacy_Test),
    pub TearDown: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartLegacy_Test),
    pub TestBody: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartLegacy_Test),
    pub Setup: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartLegacy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EnvelopeHeaderTest_EnvelopeStartLegacy_Test_VTABLE: rt::Const<(
    rt::VTable<EnvelopeHeaderTest_EnvelopeStartLegacy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EnvelopeHeaderTest_EnvelopeStartLegacy_Test_vtable {
        destroy: EnvelopeHeaderTest_EnvelopeStartLegacy_Test::dtor,
        delete: |p0| unsafe {
            EnvelopeHeaderTest_EnvelopeStartLegacy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EnvelopeHeaderTest_EnvelopeStartLegacy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EnvelopeHeaderTest_EnvelopeStartLegacy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const EnvelopeHeaderTest_EnvelopeStartLegacy_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 2, 0xbf, 0xff] as *const [u8; 8] as *const u8,
                __size_: 8,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        let mut result = EnvelopeHeader::Parse(SpanFrom_vector_u8_void(&raw const bytes));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"result.status()".as_ptr(),
                    StatusOr_EnvelopeHeader::status(&raw const result),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1296,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_EqMatcher_u32::call_usize(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_EqMatcher_u32(Eq_u32(6)),
                c"(*result).header_size()".as_ptr(),
                &(*StatusOr_EnvelopeHeader::op_deref(&raw mut result)).header_size(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1297,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_EqMatcher_u32::call_usize(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_EqMatcher_u32(Eq_u32(2)),
                c"(*result).content_size()".as_ptr(),
                &(*StatusOr_EnvelopeHeader::op_deref(&raw mut result)).content_size(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1298,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_EqMatcher_u32::call_usize(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_EqMatcher_u32(Eq_u32(8)),
                c"(*result).outer_size()".as_ptr(),
                &(*StatusOr_EnvelopeHeader::op_deref(&raw mut result)).outer_size(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1299,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static EnvelopeHeaderTest_EnvelopeStartLegacy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EnvelopeHeaderTest_EnvelopeStartLegacy_Test_test_info_() {
    *EnvelopeHeaderTest_EnvelopeStartLegacy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_04c1);
        string::ctor_0(t_1.p(), c"EnvelopeHeaderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnvelopeStartLegacy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1290,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1290,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1290,
            ),
            unique_ptr_04c1::release({
                *t_4.p() = make_unique_7b0f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EnvelopeHeaderTest_EnvelopeStartLegacy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test_vtable {
    pub destroy: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test),
    pub delete: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test),
    pub SetUp: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test),
    pub TearDown: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test),
    pub TestBody: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test),
    pub Setup:
        unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test_VTABLE: rt::Const<(
    rt::VTable<EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test_vtable {
        destroy: EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test::dtor,
        delete: |p0| unsafe {
            EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x18, 0x5a, 0, 0, 0, 2, 0xbf, 0xff] as *const [u8; 9] as *const u8,
                __size_: 9,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        let mut result = EnvelopeHeader::Parse(SpanFrom_vector_u8_void(&raw const bytes));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"result.status()".as_ptr(),
                    StatusOr_EnvelopeHeader::status(&raw const result),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1309,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_EqMatcher_u32::call_usize(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_EqMatcher_u32(Eq_u32(7)),
                c"(*result).header_size()".as_ptr(),
                &(*StatusOr_EnvelopeHeader::op_deref(&raw mut result)).header_size(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1310,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_EqMatcher_u32::call_usize(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_EqMatcher_u32(Eq_u32(2)),
                c"(*result).content_size()".as_ptr(),
                &(*StatusOr_EnvelopeHeader::op_deref(&raw mut result)).content_size(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_EqMatcher_u32::call_usize(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_EqMatcher_u32(Eq_u32(9)),
                c"(*result).outer_size()".as_ptr(),
                &(*StatusOr_EnvelopeHeader::op_deref(&raw mut result)).outer_size(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1312,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test_test_info_() {
    *EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_695f);
        string::ctor_0(t_1.p(), c"EnvelopeHeaderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnvelopeStartSpecCompliant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1302,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1302,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1302,
            ),
            unique_ptr_695f::release({
                *t_4.p() = make_unique_206c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EnvelopeHeaderTest_EnvelopeStartSpecCompliant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTest_EnvelopeStartShortLen_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTest_EnvelopeStartShortLen_Test_vtable {
    pub destroy: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartShortLen_Test),
    pub delete: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartShortLen_Test),
    pub SetUp: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartShortLen_Test),
    pub TearDown: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartShortLen_Test),
    pub TestBody: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartShortLen_Test),
    pub Setup: unsafe fn(*mut EnvelopeHeaderTest_EnvelopeStartShortLen_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EnvelopeHeaderTest_EnvelopeStartShortLen_Test_VTABLE: rt::Const<(
    rt::VTable<EnvelopeHeaderTest_EnvelopeStartShortLen_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EnvelopeHeaderTest_EnvelopeStartShortLen_Test_vtable {
        destroy: EnvelopeHeaderTest_EnvelopeStartShortLen_Test::dtor,
        delete: |p0| unsafe {
            EnvelopeHeaderTest_EnvelopeStartShortLen_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EnvelopeHeaderTest_EnvelopeStartShortLen_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EnvelopeHeaderTest_EnvelopeStartShortLen_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const EnvelopeHeaderTest_EnvelopeStartShortLen_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x18, 0x58, 2, 0xbf, 0xff] as *const [u8; 6] as *const u8,
                __size_: 6,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        let mut result = EnvelopeHeader::Parse(SpanFrom_vector_u8_void(&raw const bytes));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"result.status()".as_ptr(),
                    StatusOr_EnvelopeHeader::status(&raw const result),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_EqMatcher_u32::call_usize(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_EqMatcher_u32(Eq_u32(4)),
                c"(*result).header_size()".as_ptr(),
                &(*StatusOr_EnvelopeHeader::op_deref(&raw mut result)).header_size(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_EqMatcher_u32::call_usize(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_EqMatcher_u32(Eq_u32(2)),
                c"(*result).content_size()".as_ptr(),
                &(*StatusOr_EnvelopeHeader::op_deref(&raw mut result)).content_size(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1324,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_EqMatcher_u32::call_usize(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_EqMatcher_u32(Eq_u32(6)),
                c"(*result).outer_size()".as_ptr(),
                &(*StatusOr_EnvelopeHeader::op_deref(&raw mut result)).outer_size(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static EnvelopeHeaderTest_EnvelopeStartShortLen_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EnvelopeHeaderTest_EnvelopeStartShortLen_Test_test_info_() {
    *EnvelopeHeaderTest_EnvelopeStartShortLen_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_36a5_236a5);
        string::ctor_0(t_1.p(), c"EnvelopeHeaderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnvelopeStartShortLen".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1315,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1315,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1315,
            ),
            __Cr_unique_ptr_36a5_236a5::release({
                *t_4.p() = make_unique_47f3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EnvelopeHeaderTest_EnvelopeStartShortLen_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTest_ParseFragment_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTest_ParseFragment_Test_vtable {
    pub destroy: unsafe fn(*mut EnvelopeHeaderTest_ParseFragment_Test),
    pub delete: unsafe fn(*mut EnvelopeHeaderTest_ParseFragment_Test),
    pub SetUp: unsafe fn(*mut EnvelopeHeaderTest_ParseFragment_Test),
    pub TearDown: unsafe fn(*mut EnvelopeHeaderTest_ParseFragment_Test),
    pub TestBody: unsafe fn(*mut EnvelopeHeaderTest_ParseFragment_Test),
    pub Setup: unsafe fn(*mut EnvelopeHeaderTest_ParseFragment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EnvelopeHeaderTest_ParseFragment_Test_VTABLE: rt::Const<(
    rt::VTable<EnvelopeHeaderTest_ParseFragment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EnvelopeHeaderTest_ParseFragment_Test_vtable {
        destroy: EnvelopeHeaderTest_ParseFragment_Test::dtor,
        delete: |p0| unsafe {
            EnvelopeHeaderTest_ParseFragment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EnvelopeHeaderTest_ParseFragment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EnvelopeHeaderTest_ParseFragment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const EnvelopeHeaderTest_ParseFragment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x18, 0x5a, 0, 0, 0, 20, 0xbf] as *const [u8; 8] as *const u8,
                __size_: 8,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        let mut result = EnvelopeHeader::ParseFromFragment(SpanFrom_vector_u8_void(&raw const bytes));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"result.status()".as_ptr(),
                    StatusOr_EnvelopeHeader::status(&raw const result),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_EqMatcher_u32::call_usize(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_EqMatcher_u32(Eq_u32(7)),
                c"(*result).header_size()".as_ptr(),
                &(*StatusOr_EnvelopeHeader::op_deref(&raw mut result)).header_size(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_EqMatcher_u32::call_usize(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_EqMatcher_u32(Eq_u32(20)),
                c"(*result).content_size()".as_ptr(),
                &(*StatusOr_EnvelopeHeader::op_deref(&raw mut result)).content_size(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_EqMatcher_u32::call_usize(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_EqMatcher_u32(Eq_u32(27)),
                c"(*result).outer_size()".as_ptr(),
                &(*StatusOr_EnvelopeHeader::op_deref(&raw mut result)).outer_size(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        result = EnvelopeHeader::Parse(SpanFrom_vector_u8_void(&raw const bytes));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, Matcher_Status);
                rt::temp!(t_15, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_15.p(), {
                    StatusIs(t_16.p(), error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, 8);
                    t_16.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_15.live(),
                    c"result.status()".as_ptr(),
                    StatusOr_EnvelopeHeader::status(&raw const result),
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1341,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
    }
}

pub static EnvelopeHeaderTest_ParseFragment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EnvelopeHeaderTest_ParseFragment_Test_test_info_() {
    *EnvelopeHeaderTest_ParseFragment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e916_2e916);
        string::ctor_0(t_1.p(), c"EnvelopeHeaderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParseFragment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1328,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1328,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1328,
            ),
            __Cr_unique_ptr_e916_2e916::release({
                *t_4.p() = make_unique_f072();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EnvelopeHeaderTest_ParseFragment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_string {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_string_vtable {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTest_string),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTest_string),
    pub SetUp: unsafe fn(*mut AppendString8EntryToMapTest_string),
    pub TearDown: unsafe fn(*mut AppendString8EntryToMapTest_string),
    pub TestBody: unsafe fn(*mut AppendString8EntryToMapTest_string),
    pub Setup: unsafe fn(*mut AppendString8EntryToMapTest_string) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AppendString8EntryToMapTest_string_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTest_string_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTest_string_vtable {
        destroy: AppendString8EntryToMapTest_string::dtor,
        delete: |p0| unsafe {
            AppendString8EntryToMapTest_string::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AppendString8EntryToMapTest_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AppendString8EntryToMapTest_string_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_vector_u8 {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_vector_u8_vtable {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTest_vector_u8),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTest_vector_u8),
    pub SetUp: unsafe fn(*mut AppendString8EntryToMapTest_vector_u8),
    pub TearDown: unsafe fn(*mut AppendString8EntryToMapTest_vector_u8),
    pub TestBody: unsafe fn(*mut AppendString8EntryToMapTest_vector_u8),
    pub Setup: unsafe fn(*mut AppendString8EntryToMapTest_vector_u8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AppendString8EntryToMapTest_vector_u8_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTest_vector_u8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTest_vector_u8_vtable {
        destroy: AppendString8EntryToMapTest_vector_u8::dtor,
        delete: |p0| unsafe {
            AppendString8EntryToMapTest_vector_u8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AppendString8EntryToMapTest_vector_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AppendString8EntryToMapTest_vector_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test_vtable {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test),
    pub SetUp: unsafe fn(*mut AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test),
    pub TearDown: unsafe fn(*mut AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test),
    pub TestBody: unsafe fn(*mut AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test),
    pub Setup: unsafe fn(
        *mut AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test_vtable {
        destroy: AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test::dtor,
        delete: |p0| unsafe {
            AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPayloadLen: u8 = 12;
        let mut bytes = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut bytes,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, kPayloadLen, 0xbf] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _bytes = rt::guard(&raw mut bytes);
        let pos_before_payload: usize = vector_u8::size(&raw const bytes).wrapping_sub(1);
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut bytes);
        EncodeString8(SpanFrom(c"value".as_ptr()), &raw mut bytes);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut bytes, &mut 0xff);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_usize(
                &raw mut gtest_ar,
                c"kPayloadLen".as_ptr(),
                c"bytes.size() - pos_before_payload".as_ptr(),
                &raw const kPayloadLen,
                &vector_u8::size(&raw const bytes).wrapping_sub(pos_before_payload),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut msg = rt::room!(vector_u8);
        vector_u8::ctor___wrap_iter_u8_ptr_0(
            &raw mut msg,
            vector_u8::begin(&raw mut bytes),
            vector_u8::end(&raw mut bytes),
        );
        let _msg = rt::guard(&raw mut msg);
        let mut status =
            AppendString8EntryToCBORMap(SpanFrom(c"foo".as_ptr()), SpanFrom(c"bar".as_ptr()), &raw mut msg);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher_Status);
                rt::temp!(t_4, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIsOk(t_5.p());
                    t_5.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(SpanFrom_vector_u8_void(&raw const msg), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_af470(
                &raw mut gtest_ar,
                c"\"{\\\"key\\\":\\\"value\\\",\\\"foo\\\":\\\"bar\\\"}\"".as_ptr(),
                c"out".as_ptr(),
                c"{\"key\":\"value\",\"foo\":\"bar\"}".as_ptr() as *const [i8; 28],
                &raw const out,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1373,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_13, Matcher_Status);
                rt::temp!(t_12, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_12.p(), {
                    StatusIsOk(t_13.p());
                    t_13.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_12.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1374,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test_test_info_() {
    *AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e91);
        string::ctor_0(t_1.p(), c"AppendString8EntryToMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AppendsEntrySuccessfully".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1354,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1354,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1354,
            ),
            unique_ptr_6e91::release({
                *t_4.p() = make_unique_b127();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AppendString8EntryToMapTest_AppendsEntrySuccessfully_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_AppendThreeEntries_Test_string {
    pub base: AppendString8EntryToMapTest_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_AppendThreeEntries_Test_string_vtable {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTest_AppendThreeEntries_Test_string),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTest_AppendThreeEntries_Test_string),
    pub SetUp: unsafe fn(*mut AppendString8EntryToMapTest_AppendThreeEntries_Test_string),
    pub TearDown: unsafe fn(*mut AppendString8EntryToMapTest_AppendThreeEntries_Test_string),
    pub TestBody: unsafe fn(*mut AppendString8EntryToMapTest_AppendThreeEntries_Test_string),
    pub Setup: unsafe fn(
        *mut AppendString8EntryToMapTest_AppendThreeEntries_Test_string,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AppendString8EntryToMapTest_AppendThreeEntries_Test_string_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTest_AppendThreeEntries_Test_string_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTest_AppendThreeEntries_Test_string_vtable {
        destroy: AppendString8EntryToMapTest_AppendThreeEntries_Test_string::dtor,
        delete: |p0| unsafe {
            AppendString8EntryToMapTest_AppendThreeEntries_Test_string::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AppendString8EntryToMapTest_AppendThreeEntries_Test_string::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AppendString8EntryToMapTest_AppendThreeEntries_Test_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AppendString8EntryToMapTest_string::ctor(this as *mut AppendString8EntryToMapTest_string);
        (*this).base.base.vptr =
            &raw const AppendString8EntryToMapTest_AppendThreeEntries_Test_string_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut encoded,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 2, EncodeIndefiniteLengthMapStart(), EncodeStop()] as *const [u8; 8]
                    as *const u8,
                __size_: 8,
            },
        );
        let _encoded = rt::guard(&raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key\"), SpanFrom(\"value\"), &encoded)".as_ptr(),
                    &AppendString8EntryToCBORMap(
                        SpanFrom(c"key".as_ptr()),
                        SpanFrom(c"value".as_ptr()),
                        &raw mut encoded,
                    ),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher_Status);
                rt::temp!(t_6, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_6.p(), {
                    StatusIsOk(t_7.p());
                    t_7.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_6.live(),
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key1\"), SpanFrom(\"value1\"), &encoded)".as_ptr(),
                    &AppendString8EntryToCBORMap(
                        SpanFrom(c"key1".as_ptr()),
                        SpanFrom(c"value1".as_ptr()),
                        &raw mut encoded,
                    ),
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_12, Matcher_Status);
                rt::temp!(t_11, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_11.p(), {
                    StatusIsOk(t_12.p());
                    t_12.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_11.live(),
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key2\"), SpanFrom(\"value2\"), &encoded)".as_ptr(),
                    &AppendString8EntryToCBORMap(
                        SpanFrom(c"key2".as_ptr()),
                        SpanFrom(c"value2".as_ptr()),
                        &raw mut encoded,
                    ),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let mut msg = rt::room!(string);
        string::ctor___wrap_iter_u8_ptr_0(
            &raw mut msg,
            vector_u8::begin(&raw mut encoded),
            vector_u8::end(&raw mut encoded),
            rt::zeroed!(allocator_i8),
        );
        let _msg = rt::guard(&raw mut msg);
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(SpanFrom_string_ref(&raw const msg), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_e9da2(
                &raw mut gtest_ar,
                c"\"{\\\"key\\\":\\\"value\\\",\\\"key1\\\":\\\"value1\\\",\\\"key2\\\":\\\"value2\\\"}\"".as_ptr(),
                c"out".as_ptr(),
                c"{\"key\":\"value\",\"key1\":\"value1\",\"key2\":\"value2\"}".as_ptr() as *const [i8; 48],
                &raw const out,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1395,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_20, Matcher_Status);
                rt::temp!(t_19, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_19.p(), {
                    StatusIsOk(t_20.p());
                    t_20.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_19.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AppendString8EntryToMapTest_string::dtor(this as *mut AppendString8EntryToMapTest_string);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8 {
    pub base: AppendString8EntryToMapTest_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8_vtable {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8),
    pub SetUp: unsafe fn(*mut AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8),
    pub TearDown: unsafe fn(*mut AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8),
    pub TestBody: unsafe fn(*mut AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8),
    pub Setup: unsafe fn(
        *mut AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8_vtable {
        destroy: AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8::dtor,
        delete: |p0| unsafe {
            AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AppendString8EntryToMapTest_vector_u8::ctor(this as *mut AppendString8EntryToMapTest_vector_u8);
        (*this).base.base.vptr =
            &raw const AppendString8EntryToMapTest_AppendThreeEntries_Test_vector_u8_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut encoded,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 2, EncodeIndefiniteLengthMapStart(), EncodeStop()] as *const [u8; 8]
                    as *const u8,
                __size_: 8,
            },
        );
        let _encoded = rt::guard(&raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key\"), SpanFrom(\"value\"), &encoded)".as_ptr(),
                    &AppendString8EntryToCBORMap(
                        SpanFrom(c"key".as_ptr()),
                        SpanFrom(c"value".as_ptr()),
                        &raw mut encoded,
                    ),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher_Status);
                rt::temp!(t_6, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_6.p(), {
                    StatusIsOk(t_7.p());
                    t_7.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_6.live(),
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key1\"), SpanFrom(\"value1\"), &encoded)".as_ptr(),
                    &AppendString8EntryToCBORMap(
                        SpanFrom(c"key1".as_ptr()),
                        SpanFrom(c"value1".as_ptr()),
                        &raw mut encoded,
                    ),
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_12, Matcher_Status);
                rt::temp!(t_11, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_11.p(), {
                    StatusIsOk(t_12.p());
                    t_12.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_11.live(),
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key2\"), SpanFrom(\"value2\"), &encoded)".as_ptr(),
                    &AppendString8EntryToCBORMap(
                        SpanFrom(c"key2".as_ptr()),
                        SpanFrom(c"value2".as_ptr()),
                        &raw mut encoded,
                    ),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let mut msg = rt::room!(vector_u8);
        vector_u8::ctor___wrap_iter_u8_ptr_0(
            &raw mut msg,
            vector_u8::begin(&raw mut encoded),
            vector_u8::end(&raw mut encoded),
        );
        let _msg = rt::guard(&raw mut msg);
        let mut out = rt::room!(string);
        string::ctor(&raw mut out);
        let _out = rt::guard(&raw mut out);
        let mut status = Status::new();
        let mut json_writer = NewJSONEncoder(&raw mut out, &raw mut status);
        let _json_writer = rt::guard(&raw mut json_writer);
        ParseCBOR(SpanFrom_vector_u8_void(&raw const msg), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_e9da2(
                &raw mut gtest_ar,
                c"\"{\\\"key\\\":\\\"value\\\",\\\"key1\\\":\\\"value1\\\",\\\"key2\\\":\\\"value2\\\"}\"".as_ptr(),
                c"out".as_ptr(),
                c"{\"key\":\"value\",\"key1\":\"value1\",\"key2\":\"value2\"}".as_ptr() as *const [i8; 48],
                &raw const out,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1395,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_20, Matcher_Status);
                rt::temp!(t_19, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_19.p(), {
                    StatusIsOk(t_20.p());
                    t_20.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_19.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AppendString8EntryToMapTest_vector_u8::dtor(this as *mut AppendString8EntryToMapTest_vector_u8);
    }
}

pub static gtest_AppendString8EntryToMapTest_AppendThreeEntries_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_AppendString8EntryToMapTest_AppendThreeEntries_registered_() {
    *gtest_AppendString8EntryToMapTest_AppendThreeEntries_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_2698::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    1377,
                );
                t_1.live()
            },
            c"AppendString8EntryToMapTest".as_ptr(),
            c"AppendThreeEntries".as_ptr(),
            0,
            {
                GenerateNames_ca07(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_MapStartExpected_Error_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_MapStartExpected_Error_Test_vtable {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTest_MapStartExpected_Error_Test),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTest_MapStartExpected_Error_Test),
    pub SetUp: unsafe fn(*mut AppendString8EntryToMapTest_MapStartExpected_Error_Test),
    pub TearDown: unsafe fn(*mut AppendString8EntryToMapTest_MapStartExpected_Error_Test),
    pub TestBody: unsafe fn(*mut AppendString8EntryToMapTest_MapStartExpected_Error_Test),
    pub Setup: unsafe fn(
        *mut AppendString8EntryToMapTest_MapStartExpected_Error_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AppendString8EntryToMapTest_MapStartExpected_Error_Test_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTest_MapStartExpected_Error_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTest_MapStartExpected_Error_Test_vtable {
        destroy: AppendString8EntryToMapTest_MapStartExpected_Error_Test::dtor,
        delete: |p0| unsafe {
            AppendString8EntryToMapTest_MapStartExpected_Error_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AppendString8EntryToMapTest_MapStartExpected_Error_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AppendString8EntryToMapTest_MapStartExpected_Error_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const AppendString8EntryToMapTest_MapStartExpected_Error_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut msg = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut msg,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 1, EncodeIndefiniteLengthArrayStart()] as *const [u8; 7]
                    as *const u8,
                __size_: 7,
            },
        );
        let _msg = rt::guard(&raw mut msg);
        let status = AppendString8EntryToCBORMap(SpanFrom(c"key".as_ptr()), SpanFrom(c"value".as_ptr()), &raw mut msg);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::CBOR_MAP_START_EXPECTED, 6);
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static AppendString8EntryToMapTest_MapStartExpected_Error_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AppendString8EntryToMapTest_MapStartExpected_Error_Test_test_info_() {
    *AppendString8EntryToMapTest_MapStartExpected_Error_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_923c);
        string::ctor_0(t_1.p(), c"AppendString8EntryToMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MapStartExpected_Error".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1399,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1399,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1399,
            ),
            unique_ptr_923c::release({
                *t_4.p() = make_unique_2dac();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AppendString8EntryToMapTest_MapStartExpected_Error_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_MapStopExpected_Error_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_MapStopExpected_Error_Test_vtable {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTest_MapStopExpected_Error_Test),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTest_MapStopExpected_Error_Test),
    pub SetUp: unsafe fn(*mut AppendString8EntryToMapTest_MapStopExpected_Error_Test),
    pub TearDown: unsafe fn(*mut AppendString8EntryToMapTest_MapStopExpected_Error_Test),
    pub TestBody: unsafe fn(*mut AppendString8EntryToMapTest_MapStopExpected_Error_Test),
    pub Setup: unsafe fn(
        *mut AppendString8EntryToMapTest_MapStopExpected_Error_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AppendString8EntryToMapTest_MapStopExpected_Error_Test_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTest_MapStopExpected_Error_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTest_MapStopExpected_Error_Test_vtable {
        destroy: AppendString8EntryToMapTest_MapStopExpected_Error_Test::dtor,
        delete: |p0| unsafe {
            AppendString8EntryToMapTest_MapStopExpected_Error_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AppendString8EntryToMapTest_MapStopExpected_Error_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AppendString8EntryToMapTest_MapStopExpected_Error_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const AppendString8EntryToMapTest_MapStopExpected_Error_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut msg = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut msg,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 2, EncodeIndefiniteLengthMapStart(), 42] as *const [u8; 8]
                    as *const u8,
                __size_: 8,
            },
        );
        let _msg = rt::guard(&raw mut msg);
        let status = AppendString8EntryToCBORMap(SpanFrom(c"key".as_ptr()), SpanFrom(c"value".as_ptr()), &raw mut msg);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::CBOR_MAP_STOP_EXPECTED, 7);
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static AppendString8EntryToMapTest_MapStopExpected_Error_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AppendString8EntryToMapTest_MapStopExpected_Error_Test_test_info_() {
    *AppendString8EntryToMapTest_MapStopExpected_Error_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec75);
        string::ctor_0(t_1.p(), c"AppendString8EntryToMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MapStopExpected_Error".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1407,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1407,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1407,
            ),
            unique_ptr_ec75::release({
                *t_4.p() = make_unique_045a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AppendString8EntryToMapTest_MapStopExpected_Error_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_InvalidEnvelope_Error_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest_InvalidEnvelope_Error_Test_vtable {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTest_InvalidEnvelope_Error_Test),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTest_InvalidEnvelope_Error_Test),
    pub SetUp: unsafe fn(*mut AppendString8EntryToMapTest_InvalidEnvelope_Error_Test),
    pub TearDown: unsafe fn(*mut AppendString8EntryToMapTest_InvalidEnvelope_Error_Test),
    pub TestBody: unsafe fn(*mut AppendString8EntryToMapTest_InvalidEnvelope_Error_Test),
    pub Setup: unsafe fn(
        *mut AppendString8EntryToMapTest_InvalidEnvelope_Error_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AppendString8EntryToMapTest_InvalidEnvelope_Error_Test_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTest_InvalidEnvelope_Error_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AppendString8EntryToMapTest_InvalidEnvelope_Error_Test_vtable {
        destroy: AppendString8EntryToMapTest_InvalidEnvelope_Error_Test::dtor,
        delete: |p0| unsafe {
            AppendString8EntryToMapTest_InvalidEnvelope_Error_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AppendString8EntryToMapTest_InvalidEnvelope_Error_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AppendString8EntryToMapTest_InvalidEnvelope_Error_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const AppendString8EntryToMapTest_InvalidEnvelope_Error_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut msg = rt::room!(vector_u8);
            vector_u8::ctor_initializer_list_u8(
                &raw mut msg,
                initializer_list_u8 {
                    __begin_: &[0x5au8, 0, 0, 0, 2, EncodeIndefiniteLengthMapStart(), EncodeStop(), 0] as *const [u8; 8]
                        as *const u8,
                    __size_: 8,
                },
            );
            let _msg = rt::guard(&raw mut msg);
            let status =
                AppendString8EntryToCBORMap(SpanFrom(c"key".as_ptr()), SpanFrom(c"value".as_ptr()), &raw mut msg);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_2, Matcher_Status);
                    rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                        StatusIs(t_2.p(), error::CBOR_INVALID_ENVELOPE, 0);
                        t_2.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                        &raw mut gtest_ar,
                        t_1.live(),
                        c"status".as_ptr(),
                        &raw const status,
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_5, AssertHelper);
                        Message::ctor(t_3.p());
                        let a_4 = t_3.live() as *const Message;
                        AssertHelper::ctor(
                            t_5.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1421,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                }
            }
        }
        {
            let mut msg = rt::room!(vector_u8);
            vector_u8::ctor_initializer_list_u8(
                &raw mut msg,
                initializer_list_u8 {
                    __begin_: &[0xd8u8, 0x7a, 0, 0, 0, 2, EncodeIndefiniteLengthMapStart(), EncodeStop()]
                        as *const [u8; 8] as *const u8,
                    __size_: 8,
                },
            );
            let _msg_2 = rt::guard(&raw mut msg);
            let status =
                AppendString8EntryToCBORMap(SpanFrom(c"key".as_ptr()), SpanFrom(c"value".as_ptr()), &raw mut msg);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_7, Matcher_Status);
                    rt::temp!(t_6, PredicateFormatterFromMatcher_Matcher_Status);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_6.p(), {
                        StatusIs(t_7.p(), error::CBOR_INVALID_ENVELOPE, 1);
                        t_7.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                        &raw mut gtest_ar,
                        t_6.live(),
                        c"status".as_ptr(),
                        &raw const status,
                    );
                }
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1428,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
        {
            let mut msg = rt::room!(vector_u8);
            vector_u8::ctor_initializer_list_u8(
                &raw mut msg,
                initializer_list_u8 {
                    __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 3, EncodeIndefiniteLengthMapStart(), EncodeStop()]
                        as *const [u8; 8] as *const u8,
                    __size_: 8,
                },
            );
            let _msg_3 = rt::guard(&raw mut msg);
            let status =
                AppendString8EntryToCBORMap(SpanFrom(c"key".as_ptr()), SpanFrom(c"value".as_ptr()), &raw mut msg);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_12, Matcher_Status);
                    rt::temp!(t_11, PredicateFormatterFromMatcher_Matcher_Status);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_11.p(), {
                        StatusIs(t_12.p(), error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, 8);
                        t_12.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                        &raw mut gtest_ar,
                        t_11.live(),
                        c"status".as_ptr(),
                        &raw const status,
                    );
                }
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1437,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
        {
            let mut msg = rt::room!(vector_u8);
            vector_u8::ctor_initializer_list_u8(
                &raw mut msg,
                initializer_list_u8 {
                    __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 1, EncodeIndefiniteLengthMapStart(), EncodeStop()]
                        as *const [u8; 8] as *const u8,
                    __size_: 8,
                },
            );
            let _msg_4 = rt::guard(&raw mut msg);
            let status =
                AppendString8EntryToCBORMap(SpanFrom(c"key".as_ptr()), SpanFrom(c"value".as_ptr()), &raw mut msg);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_17, Matcher_Status);
                    rt::temp!(t_16, PredicateFormatterFromMatcher_Matcher_Status);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_16.p(), {
                        StatusIs(t_17.p(), error::CBOR_INVALID_ENVELOPE, 0);
                        t_17.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                        &raw mut gtest_ar,
                        t_16.live(),
                        c"status".as_ptr(),
                        &raw const status,
                    );
                }
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_18, Message);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = t_18.live() as *const Message;
                        AssertHelper::ctor(
                            t_20.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            1445,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                }
            }
        }
    }
}

pub static AppendString8EntryToMapTest_InvalidEnvelope_Error_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AppendString8EntryToMapTest_InvalidEnvelope_Error_Test_test_info_() {
    *AppendString8EntryToMapTest_InvalidEnvelope_Error_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_12a5_812a5);
        string::ctor_0(t_1.p(), c"AppendString8EntryToMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidEnvelope_Error".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1415,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1415,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1415,
            ),
            __Cr_unique_ptr_12a5_812a5::release({
                *t_4.p() = make_unique_df67();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AppendString8EntryToMapTest_InvalidEnvelope_Error_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_HandlesEmptyStringKey_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_HandlesEmptyStringKey_Test_vtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTest_HandlesEmptyStringKey_Test),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTest_HandlesEmptyStringKey_Test),
    pub SetUp: unsafe fn(*mut GetString8ValueFromMapTest_HandlesEmptyStringKey_Test),
    pub TearDown: unsafe fn(*mut GetString8ValueFromMapTest_HandlesEmptyStringKey_Test),
    pub TestBody: unsafe fn(*mut GetString8ValueFromMapTest_HandlesEmptyStringKey_Test),
    pub Setup: unsafe fn(
        *mut GetString8ValueFromMapTest_HandlesEmptyStringKey_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GetString8ValueFromMapTest_HandlesEmptyStringKey_Test_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTest_HandlesEmptyStringKey_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTest_HandlesEmptyStringKey_Test_vtable {
        destroy: GetString8ValueFromMapTest_HandlesEmptyStringKey_Test::dtor,
        delete: |p0| unsafe {
            GetString8ValueFromMapTest_HandlesEmptyStringKey_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GetString8ValueFromMapTest_HandlesEmptyStringKey_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GetString8ValueFromMapTest_HandlesEmptyStringKey_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GetString8ValueFromMapTest_HandlesEmptyStringKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut encoded,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 2, EncodeIndefiniteLengthMapStart(), EncodeStop()] as *const [u8; 8]
                    as *const u8,
                __size_: 8,
            },
        );
        let _encoded = rt::guard(&raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"AppendString8EntryToCBORMap(SpanFrom(\"\"), SpanFrom(\"value1\"), &encoded)".as_ptr(),
                    &AppendString8EntryToCBORMap(
                        SpanFrom(rt::EMPTY.as_ptr()),
                        SpanFrom(c"value1".as_ptr()),
                        &raw mut encoded,
                    ),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1458,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher_Status);
                rt::temp!(t_6, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_6.p(), {
                    StatusIsOk(t_7.p());
                    t_7.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_6.live(),
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key2\"), SpanFrom(\"value2\"), &encoded)".as_ptr(),
                    &AppendString8EntryToCBORMap(
                        SpanFrom(c"key2".as_ptr()),
                        SpanFrom(c"value2".as_ptr()),
                        &raw mut encoded,
                    ),
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1461,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let result1 = GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const encoded), SpanFrom(rt::EMPTY.as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_11, string);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_325d2(
                    &raw mut gtest_ar,
                    c"\"value1\"".as_ptr(),
                    c"std::string(result1.begin(), result1.end())".as_ptr(),
                    c"value1".as_ptr() as *const [i8; 7],
                    {
                        string::ctor___wrap_iter_const_u8_ptr_0(
                            t_11.p(),
                            result1.begin(),
                            result1.end(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_11.live()
                    },
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1465,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        let result2 = GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const encoded), SpanFrom(c"key2".as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_15, string);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_325d2(
                    &raw mut gtest_ar,
                    c"\"value2\"".as_ptr(),
                    c"std::string(result2.begin(), result2.end())".as_ptr(),
                    c"value2".as_ptr() as *const [i8; 7],
                    {
                        string::ctor___wrap_iter_const_u8_ptr_0(
                            t_15.p(),
                            result2.begin(),
                            result2.end(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_15.live()
                    },
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1469,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static GetString8ValueFromMapTest_HandlesEmptyStringKey_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GetString8ValueFromMapTest_HandlesEmptyStringKey_Test_test_info_() {
    *GetString8ValueFromMapTest_HandlesEmptyStringKey_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4cc4);
        string::ctor_0(t_1.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlesEmptyStringKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1453,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1453,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1453,
            ),
            unique_ptr_4cc4::release({
                *t_4.p() = make_unique_9a1c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTest_HandlesEmptyStringKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test_vtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test),
    pub SetUp: unsafe fn(*mut GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test),
    pub TearDown: unsafe fn(*mut GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test),
    pub TestBody: unsafe fn(*mut GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test),
    pub Setup: unsafe fn(
        *mut GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test_vtable {
        destroy: GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test::dtor,
        delete: |p0| unsafe {
            GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut encoded,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 2, EncodeIndefiniteLengthMapStart(), EncodeStop()] as *const [u8; 8]
                    as *const u8,
                __size_: 8,
            },
        );
        let _encoded = rt::guard(&raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key1\"), SpanFrom(\"value1\"), &encoded)".as_ptr(),
                    &AppendString8EntryToCBORMap(
                        SpanFrom(c"key1".as_ptr()),
                        SpanFrom(c"value1".as_ptr()),
                        &raw mut encoded,
                    ),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher_Status);
                rt::temp!(t_6, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_6.p(), {
                    StatusIsOk(t_7.p());
                    t_7.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_6.live(),
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key2\"), SpanFrom(\"value2\"), &encoded)".as_ptr(),
                    &AppendString8EntryToCBORMap(
                        SpanFrom(c"key2".as_ptr()),
                        SpanFrom(c"value2".as_ptr()),
                        &raw mut encoded,
                    ),
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1480,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let result1 = GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const encoded), SpanFrom(c"key1".as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_11, string);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_325d2(
                    &raw mut gtest_ar,
                    c"\"value1\"".as_ptr(),
                    c"std::string(result1.begin(), result1.end())".as_ptr(),
                    c"value1".as_ptr() as *const [i8; 7],
                    {
                        string::ctor___wrap_iter_const_u8_ptr_0(
                            t_11.p(),
                            result1.begin(),
                            result1.end(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_11.live()
                    },
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1484,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        let result2 = GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const encoded), SpanFrom(c"key2".as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_15, string);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_325d2(
                    &raw mut gtest_ar,
                    c"\"value2\"".as_ptr(),
                    c"std::string(result2.begin(), result2.end())".as_ptr(),
                    c"value2".as_ptr() as *const [i8; 7],
                    {
                        string::ctor___wrap_iter_const_u8_ptr_0(
                            t_15.p(),
                            result2.begin(),
                            result2.end(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_15.live()
                    },
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1488,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test_test_info_() {
    *GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4398);
        string::ctor_0(t_1.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExtractsValueSuccessfully".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1472,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1472,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1472,
            ),
            unique_ptr_4398::release({
                *t_4.p() = make_unique_437a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTest_ExtractsValueSuccessfully_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_HandlesMissingKey_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_HandlesMissingKey_Test_vtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTest_HandlesMissingKey_Test),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTest_HandlesMissingKey_Test),
    pub SetUp: unsafe fn(*mut GetString8ValueFromMapTest_HandlesMissingKey_Test),
    pub TearDown: unsafe fn(*mut GetString8ValueFromMapTest_HandlesMissingKey_Test),
    pub TestBody: unsafe fn(*mut GetString8ValueFromMapTest_HandlesMissingKey_Test),
    pub Setup:
        unsafe fn(*mut GetString8ValueFromMapTest_HandlesMissingKey_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GetString8ValueFromMapTest_HandlesMissingKey_Test_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTest_HandlesMissingKey_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTest_HandlesMissingKey_Test_vtable {
        destroy: GetString8ValueFromMapTest_HandlesMissingKey_Test::dtor,
        delete: |p0| unsafe {
            GetString8ValueFromMapTest_HandlesMissingKey_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GetString8ValueFromMapTest_HandlesMissingKey_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GetString8ValueFromMapTest_HandlesMissingKey_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GetString8ValueFromMapTest_HandlesMissingKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut encoded,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 2, EncodeIndefiniteLengthMapStart(), EncodeStop()] as *const [u8; 8]
                    as *const u8,
                __size_: 8,
            },
        );
        let _encoded = rt::guard(&raw mut encoded);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Status);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Status);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Status::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"AppendString8EntryToCBORMap(SpanFrom(\"key1\"), SpanFrom(\"value1\"), &encoded)".as_ptr(),
                    &AppendString8EntryToCBORMap(
                        SpanFrom(c"key1".as_ptr()),
                        SpanFrom(c"value1".as_ptr()),
                        &raw mut encoded,
                    ),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1496,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        let result =
            GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const encoded), SpanFrom(c"missing_key".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, string);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1500,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static GetString8ValueFromMapTest_HandlesMissingKey_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GetString8ValueFromMapTest_HandlesMissingKey_Test_test_info_() {
    *GetString8ValueFromMapTest_HandlesMissingKey_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2749);
        string::ctor_0(t_1.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlesMissingKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1491,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1491,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1491,
            ),
            unique_ptr_2749::release({
                *t_4.p() = make_unique_cf28();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTest_HandlesMissingKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test_vtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test),
    pub SetUp: unsafe fn(*mut GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test),
    pub TearDown: unsafe fn(*mut GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test),
    pub TestBody: unsafe fn(*mut GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test),
    pub Setup: unsafe fn(
        *mut GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test_vtable {
        destroy: GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test::dtor,
        delete: |p0| unsafe {
            GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"int_key".as_ptr()), &raw mut encoded);
        EncodeInt32(42, &raw mut encoded);
        EncodeString8(SpanFrom(c"string_key".as_ptr()), &raw mut encoded);
        EncodeString8(SpanFrom(c"string_value".as_ptr()), &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut encoded);
        let result1 =
            GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const encoded), SpanFrom(c"int_key".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result1.empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1520,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result1.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let result2 =
            GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const encoded), SpanFrom(c"string_key".as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, string);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_802f4(
                    &raw mut gtest_ar,
                    c"\"string_value\"".as_ptr(),
                    c"std::string(result2.begin(), result2.end())".as_ptr(),
                    c"string_value".as_ptr() as *const [i8; 13],
                    {
                        string::ctor___wrap_iter_const_u8_ptr_0(
                            t_5.p(),
                            result2.begin(),
                            result2.end(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_5.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                        1524,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test_test_info_() {
    *GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2490);
        string::ctor_0(t_1.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlesNonStringValuesGracefully".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1503,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1503,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1503,
            ),
            unique_ptr_2490::release({
                *t_4.p() = make_unique_037e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTest_HandlesNonStringValuesGracefully_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_HandlesErrorValue_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_HandlesErrorValue_Test_vtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTest_HandlesErrorValue_Test),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTest_HandlesErrorValue_Test),
    pub SetUp: unsafe fn(*mut GetString8ValueFromMapTest_HandlesErrorValue_Test),
    pub TearDown: unsafe fn(*mut GetString8ValueFromMapTest_HandlesErrorValue_Test),
    pub TestBody: unsafe fn(*mut GetString8ValueFromMapTest_HandlesErrorValue_Test),
    pub Setup:
        unsafe fn(*mut GetString8ValueFromMapTest_HandlesErrorValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GetString8ValueFromMapTest_HandlesErrorValue_Test_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTest_HandlesErrorValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTest_HandlesErrorValue_Test_vtable {
        destroy: GetString8ValueFromMapTest_HandlesErrorValue_Test::dtor,
        delete: |p0| unsafe {
            GetString8ValueFromMapTest_HandlesErrorValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GetString8ValueFromMapTest_HandlesErrorValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GetString8ValueFromMapTest_HandlesErrorValue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GetString8ValueFromMapTest_HandlesErrorValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Envelope with 2 bytes of content:
        // [Map Start (0xbf), String Start length 1 (0x61)].
        // The string key is truncated (missing its data byte), which triggers
        // CBORTokenTag::ERROR_VALUE.
        let mut encoded = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut encoded,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 2, EncodeIndefiniteLengthMapStart(), 0x61] as *const [u8; 8]
                    as *const u8,
                __size_: 8,
            },
        );
        let _encoded = rt::guard(&raw mut encoded);
        // Without the fix for the infinite loop, this call would never return.
        let result = GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const encoded), SpanFrom(c"key".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1541,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GetString8ValueFromMapTest_HandlesErrorValue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GetString8ValueFromMapTest_HandlesErrorValue_Test_test_info_() {
    *GetString8ValueFromMapTest_HandlesErrorValue_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a94d);
        string::ctor_0(t_1.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlesErrorValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1527,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1527,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1527,
            ),
            unique_ptr_a94d::release({
                *t_4.p() = make_unique_f205();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTest_HandlesErrorValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_RejectsDuplicateKeys_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_RejectsDuplicateKeys_Test_vtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTest_RejectsDuplicateKeys_Test),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTest_RejectsDuplicateKeys_Test),
    pub SetUp: unsafe fn(*mut GetString8ValueFromMapTest_RejectsDuplicateKeys_Test),
    pub TearDown: unsafe fn(*mut GetString8ValueFromMapTest_RejectsDuplicateKeys_Test),
    pub TestBody: unsafe fn(*mut GetString8ValueFromMapTest_RejectsDuplicateKeys_Test),
    pub Setup:
        unsafe fn(*mut GetString8ValueFromMapTest_RejectsDuplicateKeys_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GetString8ValueFromMapTest_RejectsDuplicateKeys_Test_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTest_RejectsDuplicateKeys_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTest_RejectsDuplicateKeys_Test_vtable {
        destroy: GetString8ValueFromMapTest_RejectsDuplicateKeys_Test::dtor,
        delete: |p0| unsafe {
            GetString8ValueFromMapTest_RejectsDuplicateKeys_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GetString8ValueFromMapTest_RejectsDuplicateKeys_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GetString8ValueFromMapTest_RejectsDuplicateKeys_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GetString8ValueFromMapTest_RejectsDuplicateKeys_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut encoded);
        EncodeString8(SpanFrom(c"value1".as_ptr()), &raw mut encoded);
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut encoded);
        EncodeString8(SpanFrom(c"value2".as_ptr()), &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut encoded);
        let result = GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const encoded), SpanFrom(c"key".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1561,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GetString8ValueFromMapTest_RejectsDuplicateKeys_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GetString8ValueFromMapTest_RejectsDuplicateKeys_Test_test_info_() {
    *GetString8ValueFromMapTest_RejectsDuplicateKeys_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_caa5);
        string::ctor_0(t_1.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsDuplicateKeys".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1544,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1544,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1544,
            ),
            unique_ptr_caa5::release({
                *t_4.p() = make_unique_370a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTest_RejectsDuplicateKeys_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_RejectsNestedStructures_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_RejectsNestedStructures_Test_vtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTest_RejectsNestedStructures_Test),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTest_RejectsNestedStructures_Test),
    pub SetUp: unsafe fn(*mut GetString8ValueFromMapTest_RejectsNestedStructures_Test),
    pub TearDown: unsafe fn(*mut GetString8ValueFromMapTest_RejectsNestedStructures_Test),
    pub TestBody: unsafe fn(*mut GetString8ValueFromMapTest_RejectsNestedStructures_Test),
    pub Setup: unsafe fn(
        *mut GetString8ValueFromMapTest_RejectsNestedStructures_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GetString8ValueFromMapTest_RejectsNestedStructures_Test_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTest_RejectsNestedStructures_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTest_RejectsNestedStructures_Test_vtable {
        destroy: GetString8ValueFromMapTest_RejectsNestedStructures_Test::dtor,
        delete: |p0| unsafe {
            GetString8ValueFromMapTest_RejectsNestedStructures_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GetString8ValueFromMapTest_RejectsNestedStructures_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GetString8ValueFromMapTest_RejectsNestedStructures_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GetString8ValueFromMapTest_RejectsNestedStructures_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"fake".as_ptr()), &raw mut encoded);
        // Nested map: {"key": "spoofed"}
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut encoded);
        EncodeString8(SpanFrom(c"spoofed".as_ptr()), &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut encoded);
        let result = GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const encoded), SpanFrom(c"key".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1582,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GetString8ValueFromMapTest_RejectsNestedStructures_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GetString8ValueFromMapTest_RejectsNestedStructures_Test_test_info_() {
    *GetString8ValueFromMapTest_RejectsNestedStructures_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_13de_813de);
        string::ctor_0(t_1.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsNestedStructures".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1564,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1564,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1564,
            ),
            __Cr_unique_ptr_13de_813de::release({
                *t_4.p() = make_unique_f287();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTest_RejectsNestedStructures_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_RejectsString16Values_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_RejectsString16Values_Test_vtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTest_RejectsString16Values_Test),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTest_RejectsString16Values_Test),
    pub SetUp: unsafe fn(*mut GetString8ValueFromMapTest_RejectsString16Values_Test),
    pub TearDown: unsafe fn(*mut GetString8ValueFromMapTest_RejectsString16Values_Test),
    pub TestBody: unsafe fn(*mut GetString8ValueFromMapTest_RejectsString16Values_Test),
    pub Setup: unsafe fn(
        *mut GetString8ValueFromMapTest_RejectsString16Values_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GetString8ValueFromMapTest_RejectsString16Values_Test_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTest_RejectsString16Values_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTest_RejectsString16Values_Test_vtable {
        destroy: GetString8ValueFromMapTest_RejectsString16Values_Test::dtor,
        delete: |p0| unsafe {
            GetString8ValueFromMapTest_RejectsString16Values_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GetString8ValueFromMapTest_RejectsString16Values_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GetString8ValueFromMapTest_RejectsString16Values_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GetString8ValueFromMapTest_RejectsString16Values_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut encoded);
        // "value16" in UTF-16LE
        let mut value16 = rt::room!(__Cr_vector_u16_afb8d);
        __Cr_vector_u16_afb8d::ctor_initializer_list_u16(
            &raw mut value16,
            initializer_list_u16 {
                __begin_: &[b'v' as u16, b'a' as u16, b'l' as u16, b'u' as u16, b'e' as u16, b'1' as u16, b'6' as u16]
                    as *const [u16; 7] as *const u16,
                __size_: 7,
            },
        );
        let _value16 = rt::guard(&raw mut value16);
        EncodeString16(SpanFrom_vector_u16_void(&raw const value16), &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut encoded);
        let result = GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const encoded), SpanFrom(c"key".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1601,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GetString8ValueFromMapTest_RejectsString16Values_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GetString8ValueFromMapTest_RejectsString16Values_Test_test_info_() {
    *GetString8ValueFromMapTest_RejectsString16Values_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fbac);
        string::ctor_0(t_1.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsString16Values".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1585,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1585,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1585,
            ),
            unique_ptr_fbac::release({
                *t_4.p() = make_unique_4899();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTest_RejectsString16Values_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test_vtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test),
    pub SetUp: unsafe fn(*mut GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test),
    pub TearDown: unsafe fn(*mut GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test),
    pub TestBody: unsafe fn(*mut GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test),
    pub Setup: unsafe fn(
        *mut GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test_vtable {
        destroy: GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test::dtor,
        delete: |p0| unsafe {
            GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut encoded);
        EncodeString8(SpanFrom(rt::EMPTY.as_ptr()), &raw mut encoded);
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut encoded);
        EncodeString8(SpanFrom(c"value2".as_ptr()), &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut encoded);
        let result = GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const encoded), SpanFrom(c"key".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1621,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test_test_info_() {
    *GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3051);
        string::ctor_0(t_1.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlesEmptyValuesWithDuplicates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1604,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1604,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1604,
            ),
            unique_ptr_3051::release({
                *t_4.p() = make_unique_5461();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTest_HandlesEmptyValuesWithDuplicates_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_RejectsTruncatedMap_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_RejectsTruncatedMap_Test_vtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTest_RejectsTruncatedMap_Test),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTest_RejectsTruncatedMap_Test),
    pub SetUp: unsafe fn(*mut GetString8ValueFromMapTest_RejectsTruncatedMap_Test),
    pub TearDown: unsafe fn(*mut GetString8ValueFromMapTest_RejectsTruncatedMap_Test),
    pub TestBody: unsafe fn(*mut GetString8ValueFromMapTest_RejectsTruncatedMap_Test),
    pub Setup:
        unsafe fn(*mut GetString8ValueFromMapTest_RejectsTruncatedMap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GetString8ValueFromMapTest_RejectsTruncatedMap_Test_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTest_RejectsTruncatedMap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTest_RejectsTruncatedMap_Test_vtable {
        destroy: GetString8ValueFromMapTest_RejectsTruncatedMap_Test::dtor,
        delete: |p0| unsafe {
            GetString8ValueFromMapTest_RejectsTruncatedMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GetString8ValueFromMapTest_RejectsTruncatedMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GetString8ValueFromMapTest_RejectsTruncatedMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GetString8ValueFromMapTest_RejectsTruncatedMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut encoded);
        let result = GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const encoded), SpanFrom(c"key".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1638,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GetString8ValueFromMapTest_RejectsTruncatedMap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GetString8ValueFromMapTest_RejectsTruncatedMap_Test_test_info_() {
    *GetString8ValueFromMapTest_RejectsTruncatedMap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_590a);
        string::ctor_0(t_1.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RejectsTruncatedMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1624,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1624,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1624,
            ),
            unique_ptr_590a::release({
                *t_4.p() = make_unique_2a5f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTest_RejectsTruncatedMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_InvalidMessage_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTest_InvalidMessage_Test_vtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTest_InvalidMessage_Test),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTest_InvalidMessage_Test),
    pub SetUp: unsafe fn(*mut GetString8ValueFromMapTest_InvalidMessage_Test),
    pub TearDown: unsafe fn(*mut GetString8ValueFromMapTest_InvalidMessage_Test),
    pub TestBody: unsafe fn(*mut GetString8ValueFromMapTest_InvalidMessage_Test),
    pub Setup:
        unsafe fn(*mut GetString8ValueFromMapTest_InvalidMessage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GetString8ValueFromMapTest_InvalidMessage_Test_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTest_InvalidMessage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GetString8ValueFromMapTest_InvalidMessage_Test_vtable {
        destroy: GetString8ValueFromMapTest_InvalidMessage_Test::dtor,
        delete: |p0| unsafe {
            GetString8ValueFromMapTest_InvalidMessage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GetString8ValueFromMapTest_InvalidMessage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GetString8ValueFromMapTest_InvalidMessage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GetString8ValueFromMapTest_InvalidMessage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut msg = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut msg,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 2, EncodeIndefiniteLengthMapStart(), 42] as *const [u8; 8]
                    as *const u8,
                __size_: 8,
            },
        );
        let _msg = rt::guard(&raw mut msg);
        let result = GetString8ValueFromMap(SpanFrom_vector_u8_void(&raw const msg), SpanFrom(c"key".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1645,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GetString8ValueFromMapTest_InvalidMessage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GetString8ValueFromMapTest_InvalidMessage_Test_test_info_() {
    *GetString8ValueFromMapTest_InvalidMessage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4694);
        string::ctor_0(t_1.p(), c"GetString8ValueFromMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1641,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1641,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1641,
            ),
            unique_ptr_4694::release({
                *t_4.p() = make_unique_2ed4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GetString8ValueFromMapTest_InvalidMessage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_FindsKeySuccessfully_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_FindsKeySuccessfully_Test_vtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTest_FindsKeySuccessfully_Test),
    pub delete: unsafe fn(*mut HasKeyInMapTest_FindsKeySuccessfully_Test),
    pub SetUp: unsafe fn(*mut HasKeyInMapTest_FindsKeySuccessfully_Test),
    pub TearDown: unsafe fn(*mut HasKeyInMapTest_FindsKeySuccessfully_Test),
    pub TestBody: unsafe fn(*mut HasKeyInMapTest_FindsKeySuccessfully_Test),
    pub Setup: unsafe fn(*mut HasKeyInMapTest_FindsKeySuccessfully_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HasKeyInMapTest_FindsKeySuccessfully_Test_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTest_FindsKeySuccessfully_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HasKeyInMapTest_FindsKeySuccessfully_Test_vtable {
        destroy: HasKeyInMapTest_FindsKeySuccessfully_Test::dtor,
        delete: |p0| unsafe {
            HasKeyInMapTest_FindsKeySuccessfully_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HasKeyInMapTest_FindsKeySuccessfully_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HasKeyInMapTest_FindsKeySuccessfully_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HasKeyInMapTest_FindsKeySuccessfully_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"key1".as_ptr()), &raw mut encoded);
        EncodeString8(SpanFrom(c"value1".as_ptr()), &raw mut encoded);
        EncodeString8(SpanFrom(c"key2".as_ptr()), &raw mut encoded);
        EncodeInt32(42, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut encoded);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"key1".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1663,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key1\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"key2".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1664,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key2\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static HasKeyInMapTest_FindsKeySuccessfully_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HasKeyInMapTest_FindsKeySuccessfully_Test_test_info_() {
    *HasKeyInMapTest_FindsKeySuccessfully_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6cd9);
        string::ctor_0(t_1.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FindsKeySuccessfully".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1648,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1648,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1648,
            ),
            unique_ptr_6cd9::release({
                *t_4.p() = make_unique_cd59();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTest_FindsKeySuccessfully_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_HandlesMissingKey_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_HandlesMissingKey_Test_vtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTest_HandlesMissingKey_Test),
    pub delete: unsafe fn(*mut HasKeyInMapTest_HandlesMissingKey_Test),
    pub SetUp: unsafe fn(*mut HasKeyInMapTest_HandlesMissingKey_Test),
    pub TearDown: unsafe fn(*mut HasKeyInMapTest_HandlesMissingKey_Test),
    pub TestBody: unsafe fn(*mut HasKeyInMapTest_HandlesMissingKey_Test),
    pub Setup: unsafe fn(*mut HasKeyInMapTest_HandlesMissingKey_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HasKeyInMapTest_HandlesMissingKey_Test_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTest_HandlesMissingKey_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HasKeyInMapTest_HandlesMissingKey_Test_vtable {
        destroy: HasKeyInMapTest_HandlesMissingKey_Test::dtor,
        delete: |p0| unsafe {
            HasKeyInMapTest_HandlesMissingKey_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HasKeyInMapTest_HandlesMissingKey_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HasKeyInMapTest_HandlesMissingKey_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HasKeyInMapTest_HandlesMissingKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"key1".as_ptr()), &raw mut encoded);
        EncodeString8(SpanFrom(c"value1".as_ptr()), &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut encoded);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"missing_key".as_ptr()),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1679,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"missing_key\"))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static HasKeyInMapTest_HandlesMissingKey_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HasKeyInMapTest_HandlesMissingKey_Test_test_info_() {
    *HasKeyInMapTest_HandlesMissingKey_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9940);
        string::ctor_0(t_1.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlesMissingKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1667,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1667,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1667,
            ),
            unique_ptr_9940::release({
                *t_4.p() = __Cr_make_unique_dc09_712_9dc09();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTest_HandlesMissingKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_WorksWithVariousValueTypes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_WorksWithVariousValueTypes_Test_vtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTest_WorksWithVariousValueTypes_Test),
    pub delete: unsafe fn(*mut HasKeyInMapTest_WorksWithVariousValueTypes_Test),
    pub SetUp: unsafe fn(*mut HasKeyInMapTest_WorksWithVariousValueTypes_Test),
    pub TearDown: unsafe fn(*mut HasKeyInMapTest_WorksWithVariousValueTypes_Test),
    pub TestBody: unsafe fn(*mut HasKeyInMapTest_WorksWithVariousValueTypes_Test),
    pub Setup:
        unsafe fn(*mut HasKeyInMapTest_WorksWithVariousValueTypes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HasKeyInMapTest_WorksWithVariousValueTypes_Test_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTest_WorksWithVariousValueTypes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HasKeyInMapTest_WorksWithVariousValueTypes_Test_vtable {
        destroy: HasKeyInMapTest_WorksWithVariousValueTypes_Test::dtor,
        delete: |p0| unsafe {
            HasKeyInMapTest_WorksWithVariousValueTypes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HasKeyInMapTest_WorksWithVariousValueTypes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HasKeyInMapTest_WorksWithVariousValueTypes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const HasKeyInMapTest_WorksWithVariousValueTypes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"string_key".as_ptr()), &raw mut encoded);
        EncodeString8(SpanFrom(c"value".as_ptr()), &raw mut encoded);
        EncodeString8(SpanFrom(c"int_key".as_ptr()), &raw mut encoded);
        EncodeInt32(42, &raw mut encoded);
        EncodeString8(SpanFrom(c"double_key".as_ptr()), &raw mut encoded);
        EncodeDouble(3.14, &raw mut encoded);
        EncodeString8(SpanFrom(c"bool_true_key".as_ptr()), &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeTrue());
        EncodeString8(SpanFrom(c"bool_false_key".as_ptr()), &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeFalse());
        EncodeString8(SpanFrom(c"null_key".as_ptr()), &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeNull());
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut encoded);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"string_key".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1709,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"string_key\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"int_key".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1710,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"int_key\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"double_key".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1711,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"double_key\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"bool_true_key".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1712,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"bool_true_key\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"bool_false_key".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1713,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"bool_false_key\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"null_key".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1714,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"null_key\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static HasKeyInMapTest_WorksWithVariousValueTypes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HasKeyInMapTest_WorksWithVariousValueTypes_Test_test_info_() {
    *HasKeyInMapTest_WorksWithVariousValueTypes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dcfc);
        string::ctor_0(t_1.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WorksWithVariousValueTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1682,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1682,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1682,
            ),
            unique_ptr_dcfc::release({
                *t_4.p() = make_unique_2f36();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTest_WorksWithVariousValueTypes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_HandlesErrorValue_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_HandlesErrorValue_Test_vtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTest_HandlesErrorValue_Test),
    pub delete: unsafe fn(*mut HasKeyInMapTest_HandlesErrorValue_Test),
    pub SetUp: unsafe fn(*mut HasKeyInMapTest_HandlesErrorValue_Test),
    pub TearDown: unsafe fn(*mut HasKeyInMapTest_HandlesErrorValue_Test),
    pub TestBody: unsafe fn(*mut HasKeyInMapTest_HandlesErrorValue_Test),
    pub Setup: unsafe fn(*mut HasKeyInMapTest_HandlesErrorValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HasKeyInMapTest_HandlesErrorValue_Test_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTest_HandlesErrorValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HasKeyInMapTest_HandlesErrorValue_Test_vtable {
        destroy: HasKeyInMapTest_HandlesErrorValue_Test::dtor,
        delete: |p0| unsafe {
            HasKeyInMapTest_HandlesErrorValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HasKeyInMapTest_HandlesErrorValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HasKeyInMapTest_HandlesErrorValue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HasKeyInMapTest_HandlesErrorValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Envelope with 2 bytes of content:
        // [Map Start (0xbf), String Start length 1 (0x61)].
        // The string key is truncated (missing its data byte), which triggers
        // CBORTokenTag::ERROR_VALUE.
        let mut encoded = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut encoded,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 2, EncodeIndefiniteLengthMapStart(), 0x61] as *const [u8; 8]
                    as *const u8,
                __size_: 8,
            },
        );
        let _encoded = rt::guard(&raw mut encoded);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"key".as_ptr()),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1727,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key\"))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static HasKeyInMapTest_HandlesErrorValue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HasKeyInMapTest_HandlesErrorValue_Test_test_info_() {
    *HasKeyInMapTest_HandlesErrorValue_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b8d);
        string::ctor_0(t_1.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlesErrorValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1717,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1717,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1717,
            ),
            unique_ptr_4b8d::release({
                *t_4.p() = make_unique_cc77();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTest_HandlesErrorValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_AllowsDuplicateKeys_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_AllowsDuplicateKeys_Test_vtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTest_AllowsDuplicateKeys_Test),
    pub delete: unsafe fn(*mut HasKeyInMapTest_AllowsDuplicateKeys_Test),
    pub SetUp: unsafe fn(*mut HasKeyInMapTest_AllowsDuplicateKeys_Test),
    pub TearDown: unsafe fn(*mut HasKeyInMapTest_AllowsDuplicateKeys_Test),
    pub TestBody: unsafe fn(*mut HasKeyInMapTest_AllowsDuplicateKeys_Test),
    pub Setup: unsafe fn(*mut HasKeyInMapTest_AllowsDuplicateKeys_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HasKeyInMapTest_AllowsDuplicateKeys_Test_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTest_AllowsDuplicateKeys_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HasKeyInMapTest_AllowsDuplicateKeys_Test_vtable {
        destroy: HasKeyInMapTest_AllowsDuplicateKeys_Test::dtor,
        delete: |p0| unsafe {
            HasKeyInMapTest_AllowsDuplicateKeys_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HasKeyInMapTest_AllowsDuplicateKeys_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HasKeyInMapTest_AllowsDuplicateKeys_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HasKeyInMapTest_AllowsDuplicateKeys_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut encoded);
        EncodeInt32(42, &raw mut encoded);
        EncodeString8(SpanFrom(c"key".as_ptr()), &raw mut encoded);
        EncodeInt32(24, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut encoded);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"key".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1745,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static HasKeyInMapTest_AllowsDuplicateKeys_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HasKeyInMapTest_AllowsDuplicateKeys_Test_test_info_() {
    *HasKeyInMapTest_AllowsDuplicateKeys_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eeb5);
        string::ctor_0(t_1.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllowsDuplicateKeys".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1730,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1730,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1730,
            ),
            unique_ptr_eeb5::release({
                *t_4.p() = make_unique_335c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTest_AllowsDuplicateKeys_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_AllowsNestedStructures_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_AllowsNestedStructures_Test_vtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTest_AllowsNestedStructures_Test),
    pub delete: unsafe fn(*mut HasKeyInMapTest_AllowsNestedStructures_Test),
    pub SetUp: unsafe fn(*mut HasKeyInMapTest_AllowsNestedStructures_Test),
    pub TearDown: unsafe fn(*mut HasKeyInMapTest_AllowsNestedStructures_Test),
    pub TestBody: unsafe fn(*mut HasKeyInMapTest_AllowsNestedStructures_Test),
    pub Setup: unsafe fn(*mut HasKeyInMapTest_AllowsNestedStructures_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HasKeyInMapTest_AllowsNestedStructures_Test_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTest_AllowsNestedStructures_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HasKeyInMapTest_AllowsNestedStructures_Test_vtable {
        destroy: HasKeyInMapTest_AllowsNestedStructures_Test::dtor,
        delete: |p0| unsafe {
            HasKeyInMapTest_AllowsNestedStructures_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HasKeyInMapTest_AllowsNestedStructures_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HasKeyInMapTest_AllowsNestedStructures_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HasKeyInMapTest_AllowsNestedStructures_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"key1".as_ptr()), &raw mut encoded);
        // Start a nested map as value.
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"inner_key".as_ptr()), &raw mut encoded);
        EncodeInt32(42, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        EncodeString8(SpanFrom(c"key2".as_ptr()), &raw mut encoded);
        EncodeInt32(24, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut encoded);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"key1".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1768,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key1\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"key2".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1769,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key2\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"inner_key".as_ptr()),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1773,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"inner_key\"))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static HasKeyInMapTest_AllowsNestedStructures_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HasKeyInMapTest_AllowsNestedStructures_Test_test_info_() {
    *HasKeyInMapTest_AllowsNestedStructures_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_83b9_a83b9);
        string::ctor_0(t_1.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllowsNestedStructures".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1748,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1748,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1748,
            ),
            __Cr_unique_ptr_83b9_a83b9::release({
                *t_4.p() = make_unique_1c0b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTest_AllowsNestedStructures_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_HandlesTruncation_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_HandlesTruncation_Test_vtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTest_HandlesTruncation_Test),
    pub delete: unsafe fn(*mut HasKeyInMapTest_HandlesTruncation_Test),
    pub SetUp: unsafe fn(*mut HasKeyInMapTest_HandlesTruncation_Test),
    pub TearDown: unsafe fn(*mut HasKeyInMapTest_HandlesTruncation_Test),
    pub TestBody: unsafe fn(*mut HasKeyInMapTest_HandlesTruncation_Test),
    pub Setup: unsafe fn(*mut HasKeyInMapTest_HandlesTruncation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HasKeyInMapTest_HandlesTruncation_Test_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTest_HandlesTruncation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HasKeyInMapTest_HandlesTruncation_Test_vtable {
        destroy: HasKeyInMapTest_HandlesTruncation_Test::dtor,
        delete: |p0| unsafe {
            HasKeyInMapTest_HandlesTruncation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HasKeyInMapTest_HandlesTruncation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HasKeyInMapTest_HandlesTruncation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HasKeyInMapTest_HandlesTruncation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut encoded = vector_u8::new();
        let _encoded = rt::guard(&raw mut encoded);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"key1".as_ptr()), &raw mut encoded);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut encoded, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut encoded);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"key1".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1790,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key1\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const encoded),
                    SpanFrom(c"key2".as_ptr()),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1793,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key2\"))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static HasKeyInMapTest_HandlesTruncation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HasKeyInMapTest_HandlesTruncation_Test_test_info_() {
    *HasKeyInMapTest_HandlesTruncation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc50);
        string::ctor_0(t_1.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlesTruncation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1776,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1776,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1776,
            ),
            unique_ptr_bc50::release({
                *t_4.p() = make_unique_9cbb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTest_HandlesTruncation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_InvalidMessage_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTest_InvalidMessage_Test_vtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTest_InvalidMessage_Test),
    pub delete: unsafe fn(*mut HasKeyInMapTest_InvalidMessage_Test),
    pub SetUp: unsafe fn(*mut HasKeyInMapTest_InvalidMessage_Test),
    pub TearDown: unsafe fn(*mut HasKeyInMapTest_InvalidMessage_Test),
    pub TestBody: unsafe fn(*mut HasKeyInMapTest_InvalidMessage_Test),
    pub Setup: unsafe fn(*mut HasKeyInMapTest_InvalidMessage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HasKeyInMapTest_InvalidMessage_Test_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTest_InvalidMessage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HasKeyInMapTest_InvalidMessage_Test_vtable {
        destroy: HasKeyInMapTest_InvalidMessage_Test::dtor,
        delete: |p0| unsafe {
            HasKeyInMapTest_InvalidMessage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HasKeyInMapTest_InvalidMessage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HasKeyInMapTest_InvalidMessage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HasKeyInMapTest_InvalidMessage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut msg = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut msg,
            initializer_list_u8 {
                __begin_: &[0xd8u8, 0x5a, 0, 0, 0, 2, EncodeIndefiniteLengthMapStart(), 42] as *const [u8; 8]
                    as *const u8,
                __size_: 8,
            },
        );
        let _msg = rt::guard(&raw mut msg);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasKeyInMap(
                    SpanFrom_vector_u8_void(&raw const msg),
                    SpanFrom(c"key".as_ptr()),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            __size_: 55,
                        },
                        1799,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasKeyInMap(SpanFrom(msg), SpanFrom(\"key\"))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static HasKeyInMapTest_InvalidMessage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HasKeyInMapTest_InvalidMessage_Test_test_info_() {
    *HasKeyInMapTest_InvalidMessage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b589);
        string::ctor_0(t_1.p(), c"HasKeyInMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1796,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1796,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".as_ptr(),
                1796,
            ),
            unique_ptr_b589::release({
                *t_4.p() = make_unique_86bd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HasKeyInMapTest_InvalidMessage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
