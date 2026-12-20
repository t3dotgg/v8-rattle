// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/json_test.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_7de8_77de8, __Cr_unique_ptr_88d5_288d5, __Cr_unique_ptr_8e2b_38e2b, __Cr_unique_ptr_cb45_9cb45,
    make_unique_T_712, unique_ptr_077f, unique_ptr_0b38, unique_ptr_0dbc, unique_ptr_1eb3, unique_ptr_2c7b,
    unique_ptr_3a32, unique_ptr_3fd4, unique_ptr_4301, unique_ptr_4403, unique_ptr_48a3, unique_ptr_49b2,
    unique_ptr_4d97, unique_ptr_5649, unique_ptr_6da9, unique_ptr_816e, unique_ptr_82ea, unique_ptr_8fb3,
    unique_ptr_9167, unique_ptr_9d8b, unique_ptr_a662, unique_ptr_aafd, unique_ptr_b5ba, unique_ptr_bce8,
    unique_ptr_c5c5, unique_ptr_ce9f, unique_ptr_cfa7, unique_ptr_d113, unique_ptr_df60, unique_ptr_e129,
    unique_ptr_e599, unique_ptr_e7b1, unique_ptr_eee5, unique_ptr_f4a6, unique_ptr_f658, unique_ptr_fb47,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_JsType, vector_string, vector_u16, vector_vector_u16};
use crate::lib::array::array_string_7;
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::test_::unittests::copies::lib::string::string_npos_;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Status;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_JsonParserTest;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, GenerateNames, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
    internal_TypeParameterizedTest_97c4b,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::Types_vector_u8_string;
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};
use crate::third_party::inspector_protocol::crdtp::json::{
    ConvertCBORToJSON, ConvertCBORToJSON_vector_u8_ptr, ConvertJSONToCBOR, ConvertJSONToCBOR_span_const_u16,
    NewJSONEncoder, ParseJSON, ParseJSON_span_const_u16,
};
use crate::third_party::inspector_protocol::crdtp::parser_handler::{ParserHandler, ParserHandler_vtable};
use crate::third_party::inspector_protocol::crdtp::span::{SpanFrom, SpanFrom_T, SpanFrom_string_ref};
use crate::third_party::inspector_protocol::crdtp::status::{Status, error};
use crate::third_party::inspector_protocol::crdtp::status_test_support::{StatusIs, StatusIsOk};
use crate::third_party::inspector_protocol::crdtp::test_platform_v8::{UTF16ToUTF8, UTF8ToUTF16};

// =============================================================================
// json::NewJSONEncoder - for encoding streaming parser events as JSON
// =============================================================================

pub unsafe fn WriteUTF8AsUTF16(writer: *mut ParserHandler, utf8: *const basic_string<i8>) {
    {
        rt::temp!(t_1, vector_u16);
        ((**(writer as *const *const ParserHandler_vtable)).HandleString16)(
            writer,
            SpanFrom_T::<u16>({
                UTF8ToUTF16(t_1.p(), SpanFrom_string_ref(utf8));
                t_1.live()
            }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_OverlongEncodings_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_OverlongEncodings_Test_vtable {
    pub destroy: unsafe fn(*mut JsonEncoder_OverlongEncodings_Test),
    pub delete: unsafe fn(*mut JsonEncoder_OverlongEncodings_Test),
    pub SetUp: unsafe fn(*mut JsonEncoder_OverlongEncodings_Test),
    pub TearDown: unsafe fn(*mut JsonEncoder_OverlongEncodings_Test),
    pub TestBody: unsafe fn(*mut JsonEncoder_OverlongEncodings_Test),
    pub Setup: unsafe fn(*mut JsonEncoder_OverlongEncodings_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonEncoder_OverlongEncodings_Test_VTABLE: rt::Const<(
    rt::VTable<JsonEncoder_OverlongEncodings_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoder_OverlongEncodings_Test_vtable {
        destroy: JsonEncoder_OverlongEncodings_Test::dtor,
        delete: |p0| unsafe {
            JsonEncoder_OverlongEncodings_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonEncoder_OverlongEncodings_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonEncoder_OverlongEncodings_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JsonEncoder_OverlongEncodings_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut status = Status::new();
        let mut writer = NewJSONEncoder(out, &raw mut status);
        let _writer = rt::guard(&raw mut writer);
        // We encode 0x7f, which is the DEL ascii character, as a 4 byte UTF8
        // sequence. This is called an overlong encoding, because only 1 byte
        // is needed to represent 0x7f as UTF8.
        rt::local!(chars, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            chars,
            initializer_list::<u8> {
                __begin_: &[
                    /* Starts 4 byte utf8 sequence */ 0xf0u8, /* continuation byte */ 0x80,
                    /* continuation byte w/ payload bit 7 set to 1. */ 0x81,
                    /* continuation byte w/ payload bits 0-6 set to 11111. */ 0xbf,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        let _chars = rt::guard(chars);
        let this_1 = writer.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleString8)(this_1, SpanFrom_T::<u8>(chars));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<3>(
                &raw mut gtest_ar,
                c"\"\\\"\\\"\"".as_ptr(),
                c"out".as_ptr(),
                c"\"\"".as_ptr() as *const [i8; 3],
                out,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static JsonEncoder_OverlongEncodings_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonEncoder_OverlongEncodings_Test_test_info_() {
    *JsonEncoder_OverlongEncodings_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a662);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OverlongEncodings".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                34,
            ),
            unique_ptr_a662::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonEncoder_OverlongEncodings_Test>>(TestFactoryImpl::<
                    JsonEncoder_OverlongEncodings_Test,
                >::internal_new_aa78b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoder_OverlongEncodings_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_NotAContinuationByte_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_NotAContinuationByte_Test_vtable {
    pub destroy: unsafe fn(*mut JsonEncoder_NotAContinuationByte_Test),
    pub delete: unsafe fn(*mut JsonEncoder_NotAContinuationByte_Test),
    pub SetUp: unsafe fn(*mut JsonEncoder_NotAContinuationByte_Test),
    pub TearDown: unsafe fn(*mut JsonEncoder_NotAContinuationByte_Test),
    pub TestBody: unsafe fn(*mut JsonEncoder_NotAContinuationByte_Test),
    pub Setup: unsafe fn(*mut JsonEncoder_NotAContinuationByte_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonEncoder_NotAContinuationByte_Test_VTABLE: rt::Const<(
    rt::VTable<JsonEncoder_NotAContinuationByte_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoder_NotAContinuationByte_Test_vtable {
        destroy: JsonEncoder_NotAContinuationByte_Test::dtor,
        delete: |p0| unsafe {
            JsonEncoder_NotAContinuationByte_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonEncoder_NotAContinuationByte_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonEncoder_NotAContinuationByte_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JsonEncoder_NotAContinuationByte_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut status = Status::new();
        let mut writer = NewJSONEncoder(out, &raw mut status);
        let _writer = rt::guard(&raw mut writer);
        // |world| encodes the globe as a 4 byte UTF8 sequence. So, naturally, it'll
        // have a start byte, followed by three continuation bytes.
        rt::local!(world, basic_string<i8>);
        <basic_string<i8>>::ctor_0(world, c"🌎".as_ptr(), rt::zeroed!(allocator<i8>));
        let _world = rt::guard(world);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"world.size()".as_ptr(),
                &4,
                &<basic_string<i8>>::__Cr_size_const_a6eef(world),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"world[1] & 0xc0".as_ptr(),
                c"0x80".as_ptr(),
                &(*<basic_string<i8>>::__Cr_op_index_usize_7901d(world, 1) as i32 & 0xc0),
                &0x80,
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
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"world[2] & 0xc0".as_ptr(),
                c"0x80".as_ptr(),
                &(*<basic_string<i8>>::__Cr_op_index_usize_7901d(world, 2) as i32 & 0xc0),
                &0x80,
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
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"world[3] & 0xc0".as_ptr(),
                c"0x80".as_ptr(),
                &(*<basic_string<i8>>::__Cr_op_index_usize_7901d(world, 3) as i32 & 0xc0),
                &0x80,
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
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        // Now create a corrupted UTF8 string, starting with the first two bytes from
        // |world|, followed by an ASCII message. Upon encountering '!', our decoder
        // will realize that it's not a continuation byte; it'll skip to the end of
        // this UTF8 sequence and continue with the next character. In this case, the
        // 'H', of "Hello".
        let mut chars = vector_JsType::new();
        let _chars = rt::guard(&raw mut chars);
        vector_JsType::__Cr_push_back_T_780bf(
            &raw mut chars,
            *<basic_string<i8>>::__Cr_op_index_usize_7901d(world, 0) as u8,
        );
        vector_JsType::__Cr_push_back_T_780bf(
            &raw mut chars,
            *<basic_string<i8>>::__Cr_op_index_usize_7901d(world, 1) as u8,
        );
        vector_JsType::__Cr_push_back_T_780bf(&raw mut chars, b'!');
        vector_JsType::__Cr_push_back_T_780bf(&raw mut chars, b'?');
        vector_JsType::__Cr_push_back_T_780bf(&raw mut chars, b'H');
        vector_JsType::__Cr_push_back_T_780bf(&raw mut chars, b'e');
        vector_JsType::__Cr_push_back_T_780bf(&raw mut chars, b'l');
        vector_JsType::__Cr_push_back_T_780bf(&raw mut chars, b'l');
        vector_JsType::__Cr_push_back_T_780bf(&raw mut chars, b'o');
        let this_13 = writer.op_arrow();
        ((**(this_13 as *const *const ParserHandler_vtable)).HandleString8)(
            this_13,
            SpanFrom_T::<u8>(&raw const chars),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<8>(
                &raw mut gtest_ar,
                c"\"\\\"Hello\\\"\"".as_ptr(),
                c"out".as_ptr(),
                c"\"Hello\"".as_ptr() as *const [i8; 8],
                out,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static JsonEncoder_NotAContinuationByte_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonEncoder_NotAContinuationByte_Test_test_info_() {
    *JsonEncoder_NotAContinuationByte_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8e2b_38e2b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NotAContinuationByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                52,
            ),
            __Cr_unique_ptr_8e2b_38e2b::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<JsonEncoder_NotAContinuationByte_Test>>(TestFactoryImpl::<
                        JsonEncoder_NotAContinuationByte_Test,
                    >::internal_new_2503b(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoder_NotAContinuationByte_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_EscapesLoneHighSurrogates_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_EscapesLoneHighSurrogates_Test_vtable {
    pub destroy: unsafe fn(*mut JsonEncoder_EscapesLoneHighSurrogates_Test),
    pub delete: unsafe fn(*mut JsonEncoder_EscapesLoneHighSurrogates_Test),
    pub SetUp: unsafe fn(*mut JsonEncoder_EscapesLoneHighSurrogates_Test),
    pub TearDown: unsafe fn(*mut JsonEncoder_EscapesLoneHighSurrogates_Test),
    pub TestBody: unsafe fn(*mut JsonEncoder_EscapesLoneHighSurrogates_Test),
    pub Setup: unsafe fn(*mut JsonEncoder_EscapesLoneHighSurrogates_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonEncoder_EscapesLoneHighSurrogates_Test_VTABLE: rt::Const<(
    rt::VTable<JsonEncoder_EscapesLoneHighSurrogates_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoder_EscapesLoneHighSurrogates_Test_vtable {
        destroy: JsonEncoder_EscapesLoneHighSurrogates_Test::dtor,
        delete: |p0| unsafe {
            JsonEncoder_EscapesLoneHighSurrogates_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonEncoder_EscapesLoneHighSurrogates_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonEncoder_EscapesLoneHighSurrogates_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JsonEncoder_EscapesLoneHighSurrogates_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This tests that the JSON encoder escapes lone high surrogates, i.e.
        // invalid code points in the range from 0xD800 to 0xDBFF. In
        // unescaped form, these cannot be represented in well-formed UTF-8 or
        // UTF-16.
        rt::local!(chars, vector_u16);
        vector_u16::__Cr_ctor_T_494ed(
            chars,
            initializer_list::<u16> {
                __begin_: &[b'a' as u16, 0xd800, b'b' as u16, 0xdada, b'c' as u16, 0xdbff, b'd' as u16]
                    as *const [u16; 7] as *const u16,
                __size_: 7,
            },
        );
        let _chars = rt::guard(chars);
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut status = Status::new();
        let mut writer = NewJSONEncoder(out, &raw mut status);
        let _writer = rt::guard(&raw mut writer);
        let this_1 = writer.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleString16)(
            this_1,
            __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_465_12c53(chars),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<25>(
                &raw mut gtest_ar,
                c"\"\\\"a\\\\ud800b\\\\udadac\\\\udbffd\\\"\"".as_ptr(),
                c"out".as_ptr(),
                c"\"a\\ud800b\\udadac\\udbffd\"".as_ptr() as *const [i8; 25],
                out,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static JsonEncoder_EscapesLoneHighSurrogates_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonEncoder_EscapesLoneHighSurrogates_Test_test_info_() {
    *JsonEncoder_EscapesLoneHighSurrogates_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9d8b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EscapesLoneHighSurrogates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                84,
            ),
            unique_ptr_9d8b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonEncoder_EscapesLoneHighSurrogates_Test>>(
                    TestFactoryImpl::<JsonEncoder_EscapesLoneHighSurrogates_Test>::internal_new_2be8b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoder_EscapesLoneHighSurrogates_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_EscapesLoneLowSurrogates_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_EscapesLoneLowSurrogates_Test_vtable {
    pub destroy: unsafe fn(*mut JsonEncoder_EscapesLoneLowSurrogates_Test),
    pub delete: unsafe fn(*mut JsonEncoder_EscapesLoneLowSurrogates_Test),
    pub SetUp: unsafe fn(*mut JsonEncoder_EscapesLoneLowSurrogates_Test),
    pub TearDown: unsafe fn(*mut JsonEncoder_EscapesLoneLowSurrogates_Test),
    pub TestBody: unsafe fn(*mut JsonEncoder_EscapesLoneLowSurrogates_Test),
    pub Setup: unsafe fn(*mut JsonEncoder_EscapesLoneLowSurrogates_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonEncoder_EscapesLoneLowSurrogates_Test_VTABLE: rt::Const<(
    rt::VTable<JsonEncoder_EscapesLoneLowSurrogates_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoder_EscapesLoneLowSurrogates_Test_vtable {
        destroy: JsonEncoder_EscapesLoneLowSurrogates_Test::dtor,
        delete: |p0| unsafe {
            JsonEncoder_EscapesLoneLowSurrogates_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonEncoder_EscapesLoneLowSurrogates_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonEncoder_EscapesLoneLowSurrogates_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JsonEncoder_EscapesLoneLowSurrogates_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This tests that the JSON encoder escapes lone low surrogates, i.e.
        // invalid code points in the range from 0xDC00 to 0xDFFF. In
        // unescaped form, these cannot be represented in well-formed UTF-8 or
        // UTF-16.
        rt::local!(chars, vector_u16);
        vector_u16::__Cr_ctor_T_494ed(
            chars,
            initializer_list::<u16> {
                __begin_: &[b'a' as u16, 0xdc00, b'b' as u16, 0xdede, b'c' as u16, 0xdfff, b'd' as u16]
                    as *const [u16; 7] as *const u16,
                __size_: 7,
            },
        );
        let _chars = rt::guard(chars);
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut status = Status::new();
        let mut writer = NewJSONEncoder(out, &raw mut status);
        let _writer = rt::guard(&raw mut writer);
        let this_1 = writer.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleString16)(
            this_1,
            __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_465_12c53(chars),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<25>(
                &raw mut gtest_ar,
                c"\"\\\"a\\\\udc00b\\\\udedec\\\\udfffd\\\"\"".as_ptr(),
                c"out".as_ptr(),
                c"\"a\\udc00b\\udedec\\udfffd\"".as_ptr() as *const [i8; 25],
                out,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static JsonEncoder_EscapesLoneLowSurrogates_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonEncoder_EscapesLoneLowSurrogates_Test_test_info_() {
    *JsonEncoder_EscapesLoneLowSurrogates_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2c7b);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"EscapesLoneLowSurrogates".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    97,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    97,
                ),
                unique_ptr_2c7b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonEncoder_EscapesLoneLowSurrogates_Test>>(
                        TestFactoryImpl::<JsonEncoder_EscapesLoneLowSurrogates_Test>::internal_new_c38d5(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JsonEncoder_EscapesLoneLowSurrogates_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_EscapesFFFF_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_EscapesFFFF_Test_vtable {
    pub destroy: unsafe fn(*mut JsonEncoder_EscapesFFFF_Test),
    pub delete: unsafe fn(*mut JsonEncoder_EscapesFFFF_Test),
    pub SetUp: unsafe fn(*mut JsonEncoder_EscapesFFFF_Test),
    pub TearDown: unsafe fn(*mut JsonEncoder_EscapesFFFF_Test),
    pub TestBody: unsafe fn(*mut JsonEncoder_EscapesFFFF_Test),
    pub Setup: unsafe fn(*mut JsonEncoder_EscapesFFFF_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonEncoder_EscapesFFFF_Test_VTABLE: rt::Const<(rt::VTable<JsonEncoder_EscapesFFFF_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsonEncoder_EscapesFFFF_Test_vtable {
            destroy: JsonEncoder_EscapesFFFF_Test::dtor,
            delete: |p0| unsafe {
                JsonEncoder_EscapesFFFF_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JsonEncoder_EscapesFFFF_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JsonEncoder_EscapesFFFF_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JsonEncoder_EscapesFFFF_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This tests that the JSON encoder will escape the UTF16 input 0xffff as
        // \uffff; useful to check this since it's an edge case.
        rt::local!(chars, vector_u16);
        vector_u16::__Cr_ctor_T_494ed(
            chars,
            initializer_list::<u16> {
                __begin_: &[b'a' as u16, b'b' as u16, b'c' as u16, 0xffff, b'd' as u16] as *const [u16; 5]
                    as *const u16,
                __size_: 5,
            },
        );
        let _chars = rt::guard(chars);
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut status = Status::new();
        let mut writer = NewJSONEncoder(out, &raw mut status);
        let _writer = rt::guard(&raw mut writer);
        let this_1 = writer.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleString16)(
            this_1,
            __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_465_12c53(chars),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<13>(
                &raw mut gtest_ar,
                c"\"\\\"abc\\\\uffffd\\\"\"".as_ptr(),
                c"out".as_ptr(),
                c"\"abc\\uffffd\"".as_ptr() as *const [i8; 13],
                out,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static JsonEncoder_EscapesFFFF_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonEncoder_EscapesFFFF_Test_test_info_() {
    *JsonEncoder_EscapesFFFF_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4403);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EscapesFFFF".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                110,
            ),
            unique_ptr_4403::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonEncoder_EscapesFFFF_Test>>(TestFactoryImpl::<
                    JsonEncoder_EscapesFFFF_Test,
                >::internal_new_d5a79(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoder_EscapesFFFF_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_Passes0x7FString8_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_Passes0x7FString8_Test_vtable {
    pub destroy: unsafe fn(*mut JsonEncoder_Passes0x7FString8_Test),
    pub delete: unsafe fn(*mut JsonEncoder_Passes0x7FString8_Test),
    pub SetUp: unsafe fn(*mut JsonEncoder_Passes0x7FString8_Test),
    pub TearDown: unsafe fn(*mut JsonEncoder_Passes0x7FString8_Test),
    pub TestBody: unsafe fn(*mut JsonEncoder_Passes0x7FString8_Test),
    pub Setup: unsafe fn(*mut JsonEncoder_Passes0x7FString8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonEncoder_Passes0x7FString8_Test_VTABLE: rt::Const<(
    rt::VTable<JsonEncoder_Passes0x7FString8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoder_Passes0x7FString8_Test_vtable {
        destroy: JsonEncoder_Passes0x7FString8_Test::dtor,
        delete: |p0| unsafe {
            JsonEncoder_Passes0x7FString8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonEncoder_Passes0x7FString8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonEncoder_Passes0x7FString8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JsonEncoder_Passes0x7FString8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(chars, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            chars,
            initializer_list::<u8> { __begin_: &[b'a', 0x7f, b'b'] as *const [u8; 3] as *const u8, __size_: 3 },
        );
        let _chars = rt::guard(chars);
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut status = Status::new();
        let mut writer = NewJSONEncoder(out, &raw mut status);
        let _writer = rt::guard(&raw mut writer);
        let this_1 = writer.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleString8)(
            this_1,
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_465_12c53(chars),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<6>(
                &raw mut gtest_ar,
                c"\"\\\"a\\x7f\" \"b\\\"\"".as_ptr(),
                c"out".as_ptr(),
                c"\"a\x7fb\"".as_ptr() as *const [i8; 6],
                out,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static JsonEncoder_Passes0x7FString8_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonEncoder_Passes0x7FString8_Test_test_info_() {
    *JsonEncoder_Passes0x7FString8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4301);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Passes0x7FString8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                121,
            ),
            unique_ptr_4301::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonEncoder_Passes0x7FString8_Test>>(TestFactoryImpl::<
                    JsonEncoder_Passes0x7FString8_Test,
                >::internal_new_573fc(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoder_Passes0x7FString8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_Passes0x7FString16_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_Passes0x7FString16_Test_vtable {
    pub destroy: unsafe fn(*mut JsonEncoder_Passes0x7FString16_Test),
    pub delete: unsafe fn(*mut JsonEncoder_Passes0x7FString16_Test),
    pub SetUp: unsafe fn(*mut JsonEncoder_Passes0x7FString16_Test),
    pub TearDown: unsafe fn(*mut JsonEncoder_Passes0x7FString16_Test),
    pub TestBody: unsafe fn(*mut JsonEncoder_Passes0x7FString16_Test),
    pub Setup: unsafe fn(*mut JsonEncoder_Passes0x7FString16_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonEncoder_Passes0x7FString16_Test_VTABLE: rt::Const<(
    rt::VTable<JsonEncoder_Passes0x7FString16_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoder_Passes0x7FString16_Test_vtable {
        destroy: JsonEncoder_Passes0x7FString16_Test::dtor,
        delete: |p0| unsafe {
            JsonEncoder_Passes0x7FString16_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonEncoder_Passes0x7FString16_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonEncoder_Passes0x7FString16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JsonEncoder_Passes0x7FString16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(chars16, vector_u16);
        vector_u16::__Cr_ctor_T_494ed(
            chars16,
            initializer_list::<u16> {
                __begin_: &[b'a' as u16, 0x7f, b'b' as u16] as *const [u16; 3] as *const u16,
                __size_: 3,
            },
        );
        let _chars16 = rt::guard(chars16);
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut status = Status::new();
        let mut writer = NewJSONEncoder(out, &raw mut status);
        let _writer = rt::guard(&raw mut writer);
        let this_1 = writer.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleString16)(
            this_1,
            __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_465_12c53(chars16),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<6>(
                &raw mut gtest_ar,
                c"\"\\\"a\\x7f\" \"b\\\"\"".as_ptr(),
                c"out".as_ptr(),
                c"\"a\x7fb\"".as_ptr() as *const [i8; 6],
                out,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static JsonEncoder_Passes0x7FString16_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonEncoder_Passes0x7FString16_Test_test_info_() {
    *JsonEncoder_Passes0x7FString16_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d113);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Passes0x7FString16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                133,
            ),
            unique_ptr_d113::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<JsonEncoder_Passes0x7FString16_Test>>(TestFactoryImpl::<
                        JsonEncoder_Passes0x7FString16_Test,
                    >::internal_new_b553e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoder_Passes0x7FString16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_IncompleteUtf8Sequence_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoder_IncompleteUtf8Sequence_Test_vtable {
    pub destroy: unsafe fn(*mut JsonEncoder_IncompleteUtf8Sequence_Test),
    pub delete: unsafe fn(*mut JsonEncoder_IncompleteUtf8Sequence_Test),
    pub SetUp: unsafe fn(*mut JsonEncoder_IncompleteUtf8Sequence_Test),
    pub TearDown: unsafe fn(*mut JsonEncoder_IncompleteUtf8Sequence_Test),
    pub TestBody: unsafe fn(*mut JsonEncoder_IncompleteUtf8Sequence_Test),
    pub Setup: unsafe fn(*mut JsonEncoder_IncompleteUtf8Sequence_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonEncoder_IncompleteUtf8Sequence_Test_VTABLE: rt::Const<(
    rt::VTable<JsonEncoder_IncompleteUtf8Sequence_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoder_IncompleteUtf8Sequence_Test_vtable {
        destroy: JsonEncoder_IncompleteUtf8Sequence_Test::dtor,
        delete: |p0| unsafe {
            JsonEncoder_IncompleteUtf8Sequence_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonEncoder_IncompleteUtf8Sequence_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonEncoder_IncompleteUtf8Sequence_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JsonEncoder_IncompleteUtf8Sequence_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut status = Status::new();
        let mut writer = NewJSONEncoder(out, &raw mut status);
        let _writer = rt::guard(&raw mut writer);
        let this_1 = writer.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleArrayBegin)(this_1); // This emits [, which starts an array.
        {
            // 🌎 takes four bytes to encode in UTF-8. We test with the first three;
            // This means we're trying to emit a string that consists solely of an
            // incomplete UTF-8 sequence. So the string in the JSON output is empty.
            rt::local!(world_utf8, basic_string<i8>);
            <basic_string<i8>>::ctor_0(world_utf8, c"🌎".as_ptr(), rt::zeroed!(allocator<i8>));
            let _world_utf8 = rt::guard(world_utf8);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"4u".as_ptr(),
                    c"world_utf8.size()".as_ptr(),
                    &4,
                    &<basic_string<i8>>::__Cr_size_const_a6eef(world_utf8),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor(
                            t_4.p(),
                            TestPartResult::kFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            156,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                    return;
                }
            }
            rt::local!(chars, vector_JsType);
            vector_JsType::ctor___wrap_iter_i8_ptr_0(
                chars,
                <basic_string<i8>>::__Cr_begin_97e26(world_utf8),
                <basic_string<i8>>::__Cr_begin_97e26(world_utf8).__Cr_op_add_isize_const_972f5(3),
            );
            let _chars = rt::guard(chars);
            let this_5 = writer.op_arrow();
            ((**(this_5 as *const *const ParserHandler_vtable)).HandleString8)(this_5, SpanFrom_T::<u8>(chars));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<4>(
                    &raw mut gtest_ar,
                    c"\"[\\\"\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    c"[\"\"".as_ptr() as *const [i8; 4],
                    out,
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            159,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_8.live(), a_7);
                    }
                }
            }
        }
        {
            // This time, the incomplete sequence is at the end of the string.
            rt::local!(msg, basic_string<i8>);
            <basic_string<i8>>::ctor_0(msg, c"Hello, \xf0\x9f\x8c".as_ptr(), rt::zeroed!(allocator<i8>));
            let _msg = rt::guard(msg);
            rt::local!(chars, vector_JsType);
            vector_JsType::ctor___wrap_iter_i8_ptr_0(
                chars,
                <basic_string<i8>>::__Cr_begin_97e26(msg),
                <basic_string<i8>>::end(msg),
            );
            let _chars_2 = rt::guard(chars);
            let this_9 = writer.op_arrow();
            ((**(this_9 as *const *const ParserHandler_vtable)).HandleString8)(this_9, SpanFrom_T::<u8>(chars));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<14>(
                    &raw mut gtest_ar,
                    c"\"[\\\"\\\",\\\"Hello, \\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    c"[\"\",\"Hello, \"".as_ptr() as *const [i8; 14],
                    out,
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            166,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
    }
}

pub static JsonEncoder_IncompleteUtf8Sequence_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonEncoder_IncompleteUtf8Sequence_Test_test_info_() {
    *JsonEncoder_IncompleteUtf8Sequence_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_0b38);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IncompleteUtf8Sequence".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    145,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    145,
                ),
                unique_ptr_0b38::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonEncoder_IncompleteUtf8Sequence_Test>>(
                        TestFactoryImpl::<JsonEncoder_IncompleteUtf8Sequence_Test>::internal_new_c12b4(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JsonEncoder_IncompleteUtf8Sequence_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTest_HelloWorld_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTest_HelloWorld_Test_vtable {
    pub destroy: unsafe fn(*mut JsonStdStringWriterTest_HelloWorld_Test),
    pub delete: unsafe fn(*mut JsonStdStringWriterTest_HelloWorld_Test),
    pub SetUp: unsafe fn(*mut JsonStdStringWriterTest_HelloWorld_Test),
    pub TearDown: unsafe fn(*mut JsonStdStringWriterTest_HelloWorld_Test),
    pub TestBody: unsafe fn(*mut JsonStdStringWriterTest_HelloWorld_Test),
    pub Setup: unsafe fn(*mut JsonStdStringWriterTest_HelloWorld_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonStdStringWriterTest_HelloWorld_Test_VTABLE: rt::Const<(
    rt::VTable<JsonStdStringWriterTest_HelloWorld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonStdStringWriterTest_HelloWorld_Test_vtable {
        destroy: JsonStdStringWriterTest_HelloWorld_Test::dtor,
        delete: |p0| unsafe {
            JsonStdStringWriterTest_HelloWorld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonStdStringWriterTest_HelloWorld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonStdStringWriterTest_HelloWorld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JsonStdStringWriterTest_HelloWorld_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut status = Status::new();
        let mut writer = NewJSONEncoder(out, &raw mut status);
        let _writer = rt::guard(&raw mut writer);
        let this_1 = writer.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleMapBegin)(this_1);
        {
            rt::temp!(t_2, basic_string<i8>);
            WriteUTF8AsUTF16(writer.get(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"msg1".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            WriteUTF8AsUTF16(writer.get(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"Hello, 🌎.".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            });
        }
        rt::local!(key, basic_string<i8>);
        <basic_string<i8>>::ctor_0(key, c"msg1-as-utf8".as_ptr(), rt::zeroed!(allocator<i8>));
        let _key = rt::guard(key);
        rt::local!(value, basic_string<i8>);
        <basic_string<i8>>::ctor_0(value, c"Hello, 🌎.".as_ptr(), rt::zeroed!(allocator<i8>));
        let _value = rt::guard(value);
        let this_4 = writer.op_arrow();
        ((**(this_4 as *const *const ParserHandler_vtable)).HandleString8)(this_4, SpanFrom_string_ref(key));
        let this_5 = writer.op_arrow();
        ((**(this_5 as *const *const ParserHandler_vtable)).HandleString8)(this_5, SpanFrom_string_ref(value));
        {
            rt::temp!(t_6, basic_string<i8>);
            WriteUTF8AsUTF16(writer.get(), {
                <basic_string<i8>>::ctor_0(t_6.p(), c"msg2".as_ptr(), rt::zeroed!(allocator<i8>));
                t_6.live()
            });
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            WriteUTF8AsUTF16(writer.get(), {
                <basic_string<i8>>::ctor_0(t_7.p(), c"\\\x08\r\n\t\x0c\"".as_ptr(), rt::zeroed!(allocator<i8>));
                t_7.live()
            });
        }
        {
            rt::temp!(t_8, basic_string<i8>);
            WriteUTF8AsUTF16(writer.get(), {
                <basic_string<i8>>::ctor_0(t_8.p(), c"nested".as_ptr(), rt::zeroed!(allocator<i8>));
                t_8.live()
            });
        }
        let this_9 = writer.op_arrow();
        ((**(this_9 as *const *const ParserHandler_vtable)).HandleMapBegin)(this_9);
        {
            rt::temp!(t_10, basic_string<i8>);
            WriteUTF8AsUTF16(writer.get(), {
                <basic_string<i8>>::ctor_0(t_10.p(), c"double".as_ptr(), rt::zeroed!(allocator<i8>));
                t_10.live()
            });
        }
        let this_11 = writer.op_arrow();
        ((**(this_11 as *const *const ParserHandler_vtable)).HandleDouble)(this_11, 3.1415);
        {
            rt::temp!(t_12, basic_string<i8>);
            WriteUTF8AsUTF16(writer.get(), {
                <basic_string<i8>>::ctor_0(t_12.p(), c"int".as_ptr(), rt::zeroed!(allocator<i8>));
                t_12.live()
            });
        }
        let this_13 = writer.op_arrow();
        ((**(this_13 as *const *const ParserHandler_vtable)).HandleInt32)(this_13, -42);
        {
            rt::temp!(t_14, basic_string<i8>);
            WriteUTF8AsUTF16(writer.get(), {
                <basic_string<i8>>::ctor_0(t_14.p(), c"bool".as_ptr(), rt::zeroed!(allocator<i8>));
                t_14.live()
            });
        }
        let this_15 = writer.op_arrow();
        ((**(this_15 as *const *const ParserHandler_vtable)).HandleBool)(this_15, false);
        {
            rt::temp!(t_16, basic_string<i8>);
            WriteUTF8AsUTF16(writer.get(), {
                <basic_string<i8>>::ctor_0(t_16.p(), c"null".as_ptr(), rt::zeroed!(allocator<i8>));
                t_16.live()
            });
        }
        let this_17 = writer.op_arrow();
        ((**(this_17 as *const *const ParserHandler_vtable)).HandleNull)(this_17);
        let this_18 = writer.op_arrow();
        ((**(this_18 as *const *const ParserHandler_vtable)).HandleMapEnd)(this_18);
        {
            rt::temp!(t_19, basic_string<i8>);
            WriteUTF8AsUTF16(writer.get(), {
                <basic_string<i8>>::ctor_0(t_19.p(), c"array".as_ptr(), rt::zeroed!(allocator<i8>));
                t_19.live()
            });
        }
        let this_20 = writer.op_arrow();
        ((**(this_20 as *const *const ParserHandler_vtable)).HandleArrayBegin)(this_20);
        let this_21 = writer.op_arrow();
        ((**(this_21 as *const *const ParserHandler_vtable)).HandleInt32)(this_21, 1);
        let this_22 = writer.op_arrow();
        ((**(this_22 as *const *const ParserHandler_vtable)).HandleInt32)(this_22, 2);
        let this_23 = writer.op_arrow();
        ((**(this_23 as *const *const ParserHandler_vtable)).HandleInt32)(this_23, 3);
        let this_24 = writer.op_arrow();
        ((**(this_24 as *const *const ParserHandler_vtable)).HandleArrayEnd)(this_24);
        let this_25 = writer.op_arrow();
        ((**(this_25 as *const *const ParserHandler_vtable)).HandleMapEnd)(this_25);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(status.ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, basic_string<i8>);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        201,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"status.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<172>(&raw mut gtest_ar, c"\"{\\\"msg1\\\":\\\"Hello, \\\\ud83c\\\\udf0e.\\\",\" \"\\\"msg1-as-utf8\\\":\\\"Hello, \\\\ud83c\\\\udf0e.\\\",\" \"\\\"msg2\\\":\\\"\\\\\\\\\\\\b\\\\r\\\\n\\\\t\\\\f\\\\\\\"\\\",\" \"\\\"nested\\\":{\\\"double\\\":3.1415,\\\"int\\\":-42,\" \"\\\"bool\\\":false,\\\"null\\\":null},\\\"array\\\":[1,2,3]}\"".as_ptr(), c"out".as_ptr(), c"{\"msg1\":\"Hello, \\ud83c\\udf0e.\",\"msg1-as-utf8\":\"Hello, \\ud83c\\udf0e.\",\"msg2\":\"\\\\\\b\\r\\n\\t\\f\\\"\",\"nested\":{\"double\":3.1415,\"int\":-42,\"bool\":false,\"null\":null},\"array\":[1,2,3]}".as_ptr() as *const [i8; 172], out);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
    }
}

pub static JsonStdStringWriterTest_HelloWorld_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonStdStringWriterTest_HelloWorld_Test_test_info_() {
    *JsonStdStringWriterTest_HelloWorld_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_c5c5);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"HelloWorld".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    170,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    170,
                ),
                unique_ptr_c5c5::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonStdStringWriterTest_HelloWorld_Test>>(
                        TestFactoryImpl::<JsonStdStringWriterTest_HelloWorld_Test>::internal_new_acdb6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JsonStdStringWriterTest_HelloWorld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test_vtable {
    pub destroy: unsafe fn(*mut JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test),
    pub delete: unsafe fn(*mut JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test),
    pub SetUp: unsafe fn(*mut JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test),
    pub TearDown: unsafe fn(*mut JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test),
    pub TestBody: unsafe fn(*mut JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test),
    pub Setup:
        unsafe fn(*mut JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test_VTABLE: rt::Const<(
    rt::VTable<JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test_vtable {
        destroy: JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test::dtor,
        delete: |p0| unsafe {
            JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that Number.MIN_SAFE_INTEGER / Number.MAX_SAFE_INTEGER from Javascript
        // are rendered as integers (no decimal point / rounding), even when we
        // encode them from double. Javascript's Number is an IEE754 double, so
        // it has 53 bits to represent integers.
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut status = Status::new();
        let mut writer = NewJSONEncoder(out, &raw mut status);
        let _writer = rt::guard(&raw mut writer);
        let this_1 = writer.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleMapBegin)(this_1);
        let this_2 = writer.op_arrow();
        ((**(this_2 as *const *const ParserHandler_vtable)).HandleString8)(
            this_2,
            SpanFrom(c"Number.MIN_SAFE_INTEGER".as_ptr()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"-0x1fffffffffffff".as_ptr(),
                c"-9007199254740991".as_ptr(),
                0x1fffffffffffffisize.wrapping_neg(),
                -9007199254740991,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        let this_6 = writer.op_arrow();
        ((**(this_6 as *const *const ParserHandler_vtable)).HandleDouble)(this_6, -9007199254740991.0); // Note HandleDouble here.
        let this_7 = writer.op_arrow();
        ((**(this_7 as *const *const ParserHandler_vtable)).HandleString8)(
            this_7,
            SpanFrom(c"Number.MAX_SAFE_INTEGER".as_ptr()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"0x1fffffffffffff".as_ptr(),
                c"9007199254740991".as_ptr(),
                0x1fffffffffffff,
                9007199254740991,
            );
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let this_11 = writer.op_arrow();
        ((**(this_11 as *const *const ParserHandler_vtable)).HandleDouble)(this_11, 9007199254740991.0); // Note HandleDouble here.
        let this_12 = writer.op_arrow();
        ((**(this_12 as *const *const ParserHandler_vtable)).HandleMapEnd)(this_12);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(status.ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        230,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"status.ok()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<89>(&raw mut gtest_ar, c"\"{\\\"Number.MIN_SAFE_INTEGER\\\":-9007199254740991,\" \"\\\"Number.MAX_SAFE_INTEGER\\\":9007199254740991}\"".as_ptr(), c"out".as_ptr(), c"{\"Number.MIN_SAFE_INTEGER\":-9007199254740991,\"Number.MAX_SAFE_INTEGER\":9007199254740991}".as_ptr() as *const [i8; 89], out);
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test_test_info_() {
    *JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e599);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ScalarsAreRenderedAsInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                211,
            ),
            unique_ptr_e599::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test>>(
                    TestFactoryImpl::<JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test>::internal_new_81051(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTest_ScalarsAreRenderedAsInt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test_vtable {
    pub destroy: unsafe fn(*mut JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test),
    pub delete: unsafe fn(*mut JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test),
    pub SetUp: unsafe fn(*mut JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test),
    pub TearDown: unsafe fn(*mut JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test),
    pub TestBody: unsafe fn(*mut JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test),
    pub Setup: unsafe fn(
        *mut JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test_VTABLE: rt::Const<(
    rt::VTable<JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test_vtable {
        destroy: JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test::dtor,
        delete: |p0| unsafe {
            JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // JSON can't represent +Infinity, -Infinity, or NaN.
        // So in practice it's mapped to null.
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut status = Status::new();
        let mut writer = NewJSONEncoder(out, &raw mut status);
        let _writer = rt::guard(&raw mut writer);
        let this_1 = writer.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleMapBegin)(this_1);
        let this_2 = writer.op_arrow();
        ((**(this_2 as *const *const ParserHandler_vtable)).HandleString8)(this_2, SpanFrom(c"Infinity".as_ptr()));
        let this_3 = writer.op_arrow();
        ((**(this_3 as *const *const ParserHandler_vtable)).HandleDouble)(this_3, f64::INFINITY);
        let this_4 = writer.op_arrow();
        ((**(this_4 as *const *const ParserHandler_vtable)).HandleString8)(this_4, SpanFrom(c"-Infinity".as_ptr()));
        let this_5 = writer.op_arrow();
        ((**(this_5 as *const *const ParserHandler_vtable)).HandleDouble)(this_5, -f64::INFINITY);
        let this_6 = writer.op_arrow();
        ((**(this_6 as *const *const ParserHandler_vtable)).HandleString8)(this_6, SpanFrom(c"NaN".as_ptr()));
        let this_7 = writer.op_arrow();
        ((**(this_7 as *const *const ParserHandler_vtable)).HandleDouble)(this_7, f64::NAN);
        let this_8 = writer.op_arrow();
        ((**(this_8 as *const *const ParserHandler_vtable)).HandleMapEnd)(this_8);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(status.ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        251,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"status.ok()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<46>(
                &raw mut gtest_ar,
                c"\"{\\\"Infinity\\\":null,\\\"-Infinity\\\":null,\\\"NaN\\\":null}\"".as_ptr(),
                c"out".as_ptr(),
                c"{\"Infinity\":null,\"-Infinity\":null,\"NaN\":null}".as_ptr() as *const [i8; 46],
                out,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test_test_info_() {
    *JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5649);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RepresentingNonFiniteValuesAsNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                237,
            ),
            unique_ptr_5649::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test>,
                >(TestFactoryImpl::<
                    JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test,
                >::internal_new_5a395());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTest_RepresentingNonFiniteValuesAsNull_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test_vtable {
    pub destroy: unsafe fn(*mut JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test),
    pub delete: unsafe fn(*mut JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test),
    pub SetUp: unsafe fn(*mut JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test),
    pub TearDown: unsafe fn(*mut JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test),
    pub TestBody: unsafe fn(*mut JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test),
    pub Setup: unsafe fn(
        *mut JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test_VTABLE: rt::Const<(
    rt::VTable<JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test_vtable {
        destroy: JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test::dtor,
        delete: |p0| unsafe {
            JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The encoder emits binary submitted to ParserHandler::HandleBinary
        // as base64. The following three examples are taken from
        // https://en.wikipedia.org/wiki/Base64.
        {
            rt::local!(out, basic_string<i8>);
            <basic_string<i8>>::ctor(out);
            let _out = rt::guard(out);
            let mut status = Status::new();
            let mut writer = NewJSONEncoder(out, &raw mut status);
            let _writer = rt::guard(&raw mut writer);
            {
                let mut t_3 = rt::room!([u8; 3]);
                rt::temp!(t_2, vector_JsType);
                let this_1 = writer.op_arrow();
                ((**(this_1 as *const *const ParserHandler_vtable)).HandleBinary)(
                    this_1,
                    SpanFrom_T::<u8>({
                        vector_JsType::__Cr_ctor_T_494ed(
                            t_2.p(),
                            initializer_list::<u8> {
                                __begin_: {
                                    t_3 = [b'M', b'a', b'n'];
                                    &raw const t_3
                                } as *const u8,
                                __size_: 3,
                            },
                        );
                        t_2.live()
                    }),
                );
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(status.ok()),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            264,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"status.ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<7>(
                    &raw mut gtest_ar,
                    c"\"\\\"TWFu\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    c"\"TWFu\"".as_ptr() as *const [i8; 7],
                    out,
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            265,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
        {
            rt::local!(out, basic_string<i8>);
            <basic_string<i8>>::ctor(out);
            let _out_2 = rt::guard(out);
            let mut status = Status::new();
            let mut writer = NewJSONEncoder(out, &raw mut status);
            let _writer_2 = rt::guard(&raw mut writer);
            {
                let mut t_13 = rt::room!([u8; 2]);
                rt::temp!(t_12, vector_JsType);
                let this_11 = writer.op_arrow();
                ((**(this_11 as *const *const ParserHandler_vtable)).HandleBinary)(
                    this_11,
                    SpanFrom_T::<u8>({
                        vector_JsType::__Cr_ctor_T_494ed(
                            t_12.p(),
                            initializer_list::<u8> {
                                __begin_: {
                                    t_13 = [b'M', b'a'];
                                    &raw const t_13
                                } as *const u8,
                                __size_: 2,
                            },
                        );
                        t_12.live()
                    }),
                );
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(status.ok()),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_14, Message);
                        rt::temp!(t_17, basic_string<i8>);
                        rt::temp!(t_16, AssertHelper);
                        Message::ctor(t_14.p());
                        let a_15 = t_14.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_16.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            272,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_17.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"status.ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_17.live()
                            }),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<7>(
                    &raw mut gtest_ar,
                    c"\"\\\"TWE=\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    c"\"TWE=\"".as_ptr() as *const [i8; 7],
                    out,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_18, Message);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = t_18.live() as *const Message;
                        AssertHelper::ctor(
                            t_20.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            273,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                }
            }
        }
        {
            rt::local!(out, basic_string<i8>);
            <basic_string<i8>>::ctor(out);
            let _out_3 = rt::guard(out);
            let mut status = Status::new();
            let mut writer = NewJSONEncoder(out, &raw mut status);
            let _writer_3 = rt::guard(&raw mut writer);
            {
                let mut t_23 = rt::room!([u8; 1]);
                rt::temp!(t_22, vector_JsType);
                let this_21 = writer.op_arrow();
                ((**(this_21 as *const *const ParserHandler_vtable)).HandleBinary)(
                    this_21,
                    SpanFrom_T::<u8>({
                        vector_JsType::__Cr_ctor_T_494ed(
                            t_22.p(),
                            initializer_list::<u8> {
                                __begin_: {
                                    t_23 = [b'M'];
                                    &raw const t_23
                                } as *const u8,
                                __size_: 1,
                            },
                        );
                        t_22.live()
                    }),
                );
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(status.ok()),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_24, Message);
                        rt::temp!(t_27, basic_string<i8>);
                        rt::temp!(t_26, AssertHelper);
                        Message::ctor(t_24.p());
                        let a_25 = t_24.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_26.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            280,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_27.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"status.ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_27.live()
                            }),
                        );
                        AssertHelper::op_assign(t_26.live(), a_25);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<7>(
                    &raw mut gtest_ar,
                    c"\"\\\"TQ==\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    c"\"TQ==\"".as_ptr() as *const [i8; 7],
                    out,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            281,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
        }
        {
            // "Hello, world.", verified with base64decode.org.
            rt::local!(out, basic_string<i8>);
            <basic_string<i8>>::ctor(out);
            let _out_4 = rt::guard(out);
            let mut status = Status::new();
            let mut writer = NewJSONEncoder(out, &raw mut status);
            let _writer_4 = rt::guard(&raw mut writer);
            {
                let mut t_33 = rt::room!([u8; 13]);
                rt::temp!(t_32, vector_JsType);
                let this_31 = writer.op_arrow();
                ((**(this_31 as *const *const ParserHandler_vtable)).HandleBinary)(
                    this_31,
                    SpanFrom_T::<u8>({
                        vector_JsType::__Cr_ctor_T_494ed(
                            t_32.p(),
                            initializer_list::<u8> {
                                __begin_: {
                                    t_33 =
                                        [b'H', b'e', b'l', b'l', b'o', b',', b' ', b'w', b'o', b'r', b'l', b'd', b'.'];
                                    &raw const t_33
                                } as *const u8,
                                __size_: 13,
                            },
                        );
                        t_32.live()
                    }),
                );
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(status.ok()),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_37, basic_string<i8>);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            289,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_37.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"status.ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_37.live()
                            }),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<23>(
                    &raw mut gtest_ar,
                    c"\"\\\"SGVsbG8sIHdvcmxkLg==\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    c"\"SGVsbG8sIHdvcmxkLg==\"".as_ptr() as *const [i8; 23],
                    out,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_38, Message);
                        rt::temp!(t_40, AssertHelper);
                        Message::ctor(t_38.p());
                        let a_39 = t_38.live() as *const Message;
                        AssertHelper::ctor(
                            t_40.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            290,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_40.live(), a_39);
                    }
                }
            }
        }
    }
}

pub static JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test_test_info_() {
    *JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f4a6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinaryEncodedAsJsonString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                255,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                255,
            ),
            unique_ptr_f4a6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test>>(
                    TestFactoryImpl::<JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test>::internal_new_c6c10(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTest_BinaryEncodedAsJsonString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTest_HandlesErrors_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTest_HandlesErrors_Test_vtable {
    pub destroy: unsafe fn(*mut JsonStdStringWriterTest_HandlesErrors_Test),
    pub delete: unsafe fn(*mut JsonStdStringWriterTest_HandlesErrors_Test),
    pub SetUp: unsafe fn(*mut JsonStdStringWriterTest_HandlesErrors_Test),
    pub TearDown: unsafe fn(*mut JsonStdStringWriterTest_HandlesErrors_Test),
    pub TestBody: unsafe fn(*mut JsonStdStringWriterTest_HandlesErrors_Test),
    pub Setup: unsafe fn(*mut JsonStdStringWriterTest_HandlesErrors_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonStdStringWriterTest_HandlesErrors_Test_VTABLE: rt::Const<(
    rt::VTable<JsonStdStringWriterTest_HandlesErrors_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonStdStringWriterTest_HandlesErrors_Test_vtable {
        destroy: JsonStdStringWriterTest_HandlesErrors_Test::dtor,
        delete: |p0| unsafe {
            JsonStdStringWriterTest_HandlesErrors_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonStdStringWriterTest_HandlesErrors_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonStdStringWriterTest_HandlesErrors_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JsonStdStringWriterTest_HandlesErrors_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // When an error is sent via HandleError, it saves it in the provided
        // status and clears the output.
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut status = Status::new();
        let mut writer = NewJSONEncoder(out, &raw mut status);
        let _writer = rt::guard(&raw mut writer);
        let this_1 = writer.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleMapBegin)(this_1);
        {
            rt::temp!(t_2, basic_string<i8>);
            WriteUTF8AsUTF16(writer.get(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"msg1".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        let this_3 = writer.op_arrow();
        ((**(this_3 as *const *const ParserHandler_vtable)).HandleError)(
            this_3,
            Status::new_Error(error::JSON_PARSER_VALUE_EXPECTED, 42),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher<Status>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::JSON_PARSER_VALUE_EXPECTED, 42);
                    t_5.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"status".as_ptr(),
                    &raw const status,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        303,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                out,
            );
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        304,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static JsonStdStringWriterTest_HandlesErrors_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonStdStringWriterTest_HandlesErrors_Test_test_info_() {
    *JsonStdStringWriterTest_HandlesErrors_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6da9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlesErrors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                294,
            ),
            unique_ptr_6da9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonStdStringWriterTest_HandlesErrors_Test>>(
                    TestFactoryImpl::<JsonStdStringWriterTest_HandlesErrors_Test>::internal_new_5aec5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTest_HandlesErrors_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTest_DoubleToString_LeadingZero_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTest_DoubleToString_LeadingZero_Test_vtable {
    pub destroy: unsafe fn(*mut JsonStdStringWriterTest_DoubleToString_LeadingZero_Test),
    pub delete: unsafe fn(*mut JsonStdStringWriterTest_DoubleToString_LeadingZero_Test),
    pub SetUp: unsafe fn(*mut JsonStdStringWriterTest_DoubleToString_LeadingZero_Test),
    pub TearDown: unsafe fn(*mut JsonStdStringWriterTest_DoubleToString_LeadingZero_Test),
    pub TestBody: unsafe fn(*mut JsonStdStringWriterTest_DoubleToString_LeadingZero_Test),
    pub Setup: unsafe fn(
        *mut JsonStdStringWriterTest_DoubleToString_LeadingZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonStdStringWriterTest_DoubleToString_LeadingZero_Test_VTABLE: rt::Const<(
    rt::VTable<JsonStdStringWriterTest_DoubleToString_LeadingZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonStdStringWriterTest_DoubleToString_LeadingZero_Test_vtable {
        destroy: JsonStdStringWriterTest_DoubleToString_LeadingZero_Test::dtor,
        delete: |p0| unsafe {
            JsonStdStringWriterTest_DoubleToString_LeadingZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonStdStringWriterTest_DoubleToString_LeadingZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonStdStringWriterTest_DoubleToString_LeadingZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const JsonStdStringWriterTest_DoubleToString_LeadingZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // In JSON, .1 must be rendered as 0.1, and -.7 must be rendered as -0.7.
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut status = Status::new();
        let mut writer = NewJSONEncoder(out, &raw mut status);
        let _writer = rt::guard(&raw mut writer);
        let this_1 = writer.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleArrayBegin)(this_1);
        let this_2 = writer.op_arrow();
        ((**(this_2 as *const *const ParserHandler_vtable)).HandleDouble)(this_2, 0.1);
        let this_3 = writer.op_arrow();
        ((**(this_3 as *const *const ParserHandler_vtable)).HandleDouble)(this_3, -0.7);
        let this_4 = writer.op_arrow();
        ((**(this_4 as *const *const ParserHandler_vtable)).HandleArrayEnd)(this_4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<11>(
                &raw mut gtest_ar,
                c"\"[0.1,-0.7]\"".as_ptr(),
                c"out".as_ptr(),
                c"[0.1,-0.7]".as_ptr() as *const [i8; 11],
                out,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static JsonStdStringWriterTest_DoubleToString_LeadingZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JsonStdStringWriterTest_DoubleToString_LeadingZero_Test_test_info_() {
    *JsonStdStringWriterTest_DoubleToString_LeadingZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e129);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoubleToString_LeadingZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                307,
            ),
            unique_ptr_e129::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonStdStringWriterTest_DoubleToString_LeadingZero_Test>>(
                    TestFactoryImpl::<JsonStdStringWriterTest_DoubleToString_LeadingZero_Test>::internal_new_bd52d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTest_DoubleToString_LeadingZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

// =============================================================================
// json::ParseJSON - for receiving streaming parser events for JSON
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Log {
    pub base: ParserHandler,
    pub log_: ostringstream,
    pub raw_log_string16_: vector_vector_u16,
    pub status_: Status,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Log_vtable {
    pub destroy: unsafe fn(*mut Log),
    pub delete: unsafe fn(*mut Log),
    pub HandleMapBegin: unsafe fn(*mut Log),
    pub HandleMapEnd: unsafe fn(*mut Log),
    pub HandleArrayBegin: unsafe fn(*mut Log),
    pub HandleArrayEnd: unsafe fn(*mut Log),
    pub HandleString8: unsafe fn(*mut Log, __Cr_span_af3c9<u8, *const u8>),
    pub HandleString16: unsafe fn(*mut Log, __Cr_span_af3c9<u16, *const u16>),
    pub HandleBinary: unsafe fn(*mut Log, __Cr_span_af3c9<u8, *const u8>),
    pub HandleDouble: unsafe fn(*mut Log, f64),
    pub HandleInt32: unsafe fn(*mut Log, i32),
    pub HandleBool: unsafe fn(*mut Log, bool),
    pub HandleNull: unsafe fn(*mut Log),
    pub HandleError: unsafe fn(*mut Log, Status),
}

pub static Log_VTABLE: rt::Const<(rt::VTable<Log_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Log_vtable {
        destroy: Log::dtor,
        delete: |p0| unsafe {
            Log::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        HandleMapBegin: Log::HandleMapBegin,
        HandleMapEnd: Log::HandleMapEnd,
        HandleArrayBegin: Log::HandleArrayBegin,
        HandleArrayEnd: Log::HandleArrayEnd,
        HandleString8: Log::HandleString8,
        HandleString16: Log::HandleString16,
        HandleBinary: Log::HandleBinary,
        HandleDouble: Log::HandleDouble,
        HandleInt32: Log::HandleInt32,
        HandleBool: Log::HandleBool,
        HandleNull: Log::HandleNull,
        HandleError: Log::HandleError,
    },
},));

impl Log {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ParserHandler) = ParserHandler::new();
        (*this).base.vptr = &raw const Log_VTABLE.0.0.slots as *const rt::Table;
        ostringstream::ctor(&raw mut (*this).log_);
        (*this).raw_log_string16_ = vector_vector_u16::new();
        (*this).status_ = Status::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Log_VTABLE.0.0.slots as *const rt::Table;
        vector_vector_u16::__Cr_dtor_ac359(&raw mut (*this).raw_log_string16_);
        ostringstream::dtor(&raw mut (*this).log_);
        ParserHandler::dtor(this as *mut ParserHandler);
    }

    #[inline]
    pub unsafe fn HandleMapBegin(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).log_ as *mut ostream, c"map begin\n".as_ptr());
    }

    #[inline]
    pub unsafe fn HandleMapEnd(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).log_ as *mut ostream, c"map end\n".as_ptr());
    }

    #[inline]
    pub unsafe fn HandleArrayBegin(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).log_ as *mut ostream, c"array begin\n".as_ptr());
    }

    #[inline]
    pub unsafe fn HandleArrayEnd(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).log_ as *mut ostream, c"array end\n".as_ptr());
    }

    #[inline]
    pub unsafe fn HandleString8(this: *mut Self, chars: __Cr_span_af3c9<u8, *const u8>) {
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(&raw mut (*this).log_ as *mut ostream, c"string8: ".as_ptr()),
                    {
                        <basic_string<i8>>::ctor___wrap_iter_const_u8_ptr_0(
                            t_1.p(),
                            chars.begin(),
                            chars.__Cr_end_const_2c54d(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                ),
                c"\n".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn HandleString16(this: *mut Self, chars: __Cr_span_af3c9<u16, *const u16>) {
        vector_vector_u16::emplace_back_fd40(
            &raw mut (*this).raw_log_string16_,
            &mut chars.begin(),
            &mut chars.__Cr_end_const_2c54d(),
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(&raw mut (*this).log_ as *mut ostream, c"string16: ".as_ptr()),
                    {
                        UTF16ToUTF8(t_1.p(), chars);
                        t_1.live()
                    },
                ),
                c"\n".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn HandleBinary(this: *mut Self, bytes: __Cr_span_af3c9<u8, *const u8>) {
        // JSON doesn't have native support for arbitrary bytes, so our parser will
        // never call this.
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"false".as_ptr()))
    }

    #[inline]
    pub unsafe fn HandleDouble(this: *mut Self, value: f64) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_f64(
                op_shl_char_traits_i8_i8_ptr(&raw mut (*this).log_ as *mut ostream, c"double: ".as_ptr()),
                value,
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn HandleInt32(this: *mut Self, value: i32) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(&raw mut (*this).log_ as *mut ostream, c"int: ".as_ptr()),
                value,
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn HandleBool(this: *mut Self, value: bool) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_bool(
                op_shl_char_traits_i8_i8_ptr(&raw mut (*this).log_ as *mut ostream, c"bool: ".as_ptr()),
                value,
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn HandleNull(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).log_ as *mut ostream, c"null\n".as_ptr());
    }

    #[inline]
    pub unsafe fn HandleError(this: *mut Self, status: Status) { (*this).status_ = status; }

    #[inline]
    pub unsafe fn str_(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).status_.ok() {
            ostringstream::str__const(ret, &raw const (*this).log_);
        } else {
            <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        }
    }

    #[inline]
    pub unsafe fn raw_log_string16(ret: *mut vector_vector_u16, this: *const Self) {
        vector_vector_u16::__Cr_ctor_T_1e377(ret, &raw const (*this).raw_log_string16_);
    }

    #[inline]
    pub unsafe fn status(this: *const Self) -> Status { (*this).status_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest {
    pub base: Test,
    pub log_: Log,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest),
    pub delete: unsafe fn(*mut JsonParserTest),
    pub SetUp: unsafe fn(*mut JsonParserTest),
    pub TearDown: unsafe fn(*mut JsonParserTest),
    pub TestBody: unsafe fn(*mut JsonParserTest),
    pub Setup: unsafe fn(*mut JsonParserTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_VTABLE: rt::Const<(rt::VTable<JsonParserTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_vtable {
        destroy: JsonParserTest::dtor,
        delete: |p0| unsafe {
            JsonParserTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const JsonParserTest_VTABLE.0.0.slots as *const rt::Table;
        Log::ctor(&raw mut (*this).log_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const JsonParserTest_VTABLE.0.0.slots as *const rt::Table;
        Log::dtor(&raw mut (*this).log_);
        Test::dtor(this as *mut Test);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_SimpleDictionary_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_SimpleDictionary_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_SimpleDictionary_Test),
    pub delete: unsafe fn(*mut JsonParserTest_SimpleDictionary_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_SimpleDictionary_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_SimpleDictionary_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_SimpleDictionary_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_SimpleDictionary_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_SimpleDictionary_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_SimpleDictionary_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_SimpleDictionary_Test_vtable {
        destroy: JsonParserTest_SimpleDictionary_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_SimpleDictionary_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_SimpleDictionary_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_SimpleDictionary_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JsonParserTest_SimpleDictionary_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"{\"foo\": 42}".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Log::status(&raw const (*this).base.log_).ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        382,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
                rt::temp!(t_5, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<41>(
                    &raw mut gtest_ar,
                    c"\"map begin\\n\" \"string16: foo\\n\" \"int: 42\\n\" \"map end\\n\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    c"map begin\nstring16: foo\nint: 42\nmap end\n".as_ptr() as *const [i8; 41],
                    {
                        Log::str_(t_5.p(), &raw const (*this).base.log_);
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static JsonParserTest_SimpleDictionary_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_SimpleDictionary_Test_test_info_() {
    *JsonParserTest_SimpleDictionary_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9167);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleDictionary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                379,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                379,
            ),
            unique_ptr_9167::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<JsonParserTest_SimpleDictionary_Test>>(TestFactoryImpl::<
                        JsonParserTest_SimpleDictionary_Test,
                    >::internal_new_59294(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_SimpleDictionary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_UsAsciiDelCornerCase_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_UsAsciiDelCornerCase_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_UsAsciiDelCornerCase_Test),
    pub delete: unsafe fn(*mut JsonParserTest_UsAsciiDelCornerCase_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_UsAsciiDelCornerCase_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_UsAsciiDelCornerCase_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_UsAsciiDelCornerCase_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_UsAsciiDelCornerCase_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_UsAsciiDelCornerCase_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_UsAsciiDelCornerCase_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_UsAsciiDelCornerCase_Test_vtable {
        destroy: JsonParserTest_UsAsciiDelCornerCase_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_UsAsciiDelCornerCase_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_UsAsciiDelCornerCase_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_UsAsciiDelCornerCase_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JsonParserTest_UsAsciiDelCornerCase_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // DEL (0x7f) is a 7 bit US-ASCII character, and while it is a control
        // character according to Unicode, it's not considered a control
        // character in https://tools.ietf.org/html/rfc7159#section-7, so
        // it can be placed directly into the JSON string, without JSON escaping.
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"{\"foo\": \"a\x7f\"}".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Log::status(&raw const (*this).base.log_).ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        398,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
                rt::temp!(t_5, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<46>(
                    &raw mut gtest_ar,
                    c"\"map begin\\n\" \"string16: foo\\n\" \"string16: a\\x7f\\n\" \"map end\\n\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    c"map begin\nstring16: foo\nstring16: a\x7f\nmap end\n".as_ptr() as *const [i8; 46],
                    {
                        Log::str_(t_5.p(), &raw const (*this).base.log_);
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        // We've seen an implementation of UTF16ToUTF8 which would replace the DEL
        // character with ' ', so this simple roundtrip tests the routines in
        // encoding_test_helper.h, to make test failures of the above easier to
        // diagnose.
        rt::local!(utf16, vector_u16);
        UTF8ToUTF16(utf16, SpanFrom_string_ref(json));
        let _utf16 = rt::guard(utf16);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, basic_string<i8>);
                EqHelper::Compare_string_string(
                    &raw mut gtest_ar,
                    c"json".as_ptr(),
                    c"UTF16ToUTF8(SpanFrom(utf16))".as_ptr(),
                    json,
                    {
                        UTF16ToUTF8(t_9.p(), SpanFrom_T::<u16>(utf16));
                        t_9.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        411,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static JsonParserTest_UsAsciiDelCornerCase_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_UsAsciiDelCornerCase_Test_test_info_() {
    *JsonParserTest_UsAsciiDelCornerCase_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_aafd);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"UsAsciiDelCornerCase".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_JsonParserTest(),
                SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    391,
                ),
                SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    391,
                ),
                unique_ptr_aafd::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_UsAsciiDelCornerCase_Test>>(
                        TestFactoryImpl::<JsonParserTest_UsAsciiDelCornerCase_Test>::internal_new_6945d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JsonParserTest_UsAsciiDelCornerCase_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_Whitespace_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_Whitespace_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_Whitespace_Test),
    pub delete: unsafe fn(*mut JsonParserTest_Whitespace_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_Whitespace_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_Whitespace_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_Whitespace_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_Whitespace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_Whitespace_Test_VTABLE: rt::Const<(rt::VTable<JsonParserTest_Whitespace_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsonParserTest_Whitespace_Test_vtable {
            destroy: JsonParserTest_Whitespace_Test::dtor,
            delete: |p0| unsafe {
                JsonParserTest_Whitespace_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JsonParserTest_Whitespace_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JsonParserTest_Whitespace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JsonParserTest_Whitespace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            json,
            c"\n  {\n\"msg\"\n: \x0b\"Hello, world.\"\t\r}\t".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Log::status(&raw const (*this).base.log_).ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
                rt::temp!(t_5, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<57>(
                    &raw mut gtest_ar,
                    c"\"map begin\\n\" \"string16: msg\\n\" \"string16: Hello, world.\\n\" \"map end\\n\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    c"map begin\nstring16: msg\nstring16: Hello, world.\nmap end\n".as_ptr() as *const [i8; 57],
                    {
                        Log::str_(t_5.p(), &raw const (*this).base.log_);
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        423,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static JsonParserTest_Whitespace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_Whitespace_Test_test_info_() {
    *JsonParserTest_Whitespace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1eb3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Whitespace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                414,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                414,
            ),
            unique_ptr_1eb3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_Whitespace_Test>>(TestFactoryImpl::<
                    JsonParserTest_Whitespace_Test,
                >::internal_new_63313(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_Whitespace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_NestedDictionary_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_NestedDictionary_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_NestedDictionary_Test),
    pub delete: unsafe fn(*mut JsonParserTest_NestedDictionary_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_NestedDictionary_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_NestedDictionary_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_NestedDictionary_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_NestedDictionary_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_NestedDictionary_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_NestedDictionary_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_NestedDictionary_Test_vtable {
        destroy: JsonParserTest_NestedDictionary_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_NestedDictionary_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_NestedDictionary_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_NestedDictionary_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JsonParserTest_NestedDictionary_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            json,
            c"{\"foo\": {\"bar\": {\"baz\": 1}, \"bar2\": 2}}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Log::status(&raw const (*this).base.log_).ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        429,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
                rt::temp!(t_5, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<126>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: foo\\n\" \"map begin\\n\" \"string16: bar\\n\" \"map begin\\n\" \"string16: baz\\n\" \"int: 1\\n\" \"map end\\n\" \"string16: bar2\\n\" \"int: 2\\n\" \"map end\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), c"map begin\nstring16: foo\nmap begin\nstring16: bar\nmap begin\nstring16: baz\nint: 1\nmap end\nstring16: bar2\nint: 2\nmap end\nmap end\n".as_ptr() as *const [i8; 126], {
                    Log::str_(t_5.p(), &raw const (*this).base.log_);
                    t_5.live()
                });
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static JsonParserTest_NestedDictionary_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_NestedDictionary_Test_test_info_() {
    *JsonParserTest_NestedDictionary_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7de8_77de8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedDictionary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                426,
            ),
            __Cr_unique_ptr_7de8_77de8::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<JsonParserTest_NestedDictionary_Test>>(TestFactoryImpl::<
                        JsonParserTest_NestedDictionary_Test,
                    >::internal_new_f25ec(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_NestedDictionary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_Doubles_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_Doubles_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_Doubles_Test),
    pub delete: unsafe fn(*mut JsonParserTest_Doubles_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_Doubles_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_Doubles_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_Doubles_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_Doubles_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_Doubles_Test_VTABLE: rt::Const<(rt::VTable<JsonParserTest_Doubles_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsonParserTest_Doubles_Test_vtable {
            destroy: JsonParserTest_Doubles_Test::dtor,
            delete: |p0| unsafe {
                JsonParserTest_Doubles_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JsonParserTest_Doubles_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JsonParserTest_Doubles_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JsonParserTest_Doubles_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"{\"foo\": 3.1415, \"bar\": 31415e-4}".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Log::status(&raw const (*this).base.log_).ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        449,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
                rt::temp!(t_5, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<77>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: foo\\n\" \"double: 3.1415\\n\" \"string16: bar\\n\" \"double: 3.1415\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), c"map begin\nstring16: foo\ndouble: 3.1415\nstring16: bar\ndouble: 3.1415\nmap end\n".as_ptr() as *const [i8; 77], {
                    Log::str_(t_5.p(), &raw const (*this).base.log_);
                    t_5.live()
                });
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        457,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static JsonParserTest_Doubles_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_Doubles_Test_test_info_() {
    *JsonParserTest_Doubles_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3fd4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Doubles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                446,
            ),
            unique_ptr_3fd4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_Doubles_Test>>(TestFactoryImpl::<
                    JsonParserTest_Doubles_Test,
                >::internal_new_d792f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_Doubles_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_Unicode_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_Unicode_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_Unicode_Test),
    pub delete: unsafe fn(*mut JsonParserTest_Unicode_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_Unicode_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_Unicode_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_Unicode_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_Unicode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_Unicode_Test_VTABLE: rt::Const<(rt::VTable<JsonParserTest_Unicode_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsonParserTest_Unicode_Test_vtable {
            destroy: JsonParserTest_Unicode_Test::dtor,
            delete: |p0| unsafe {
                JsonParserTest_Unicode_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JsonParserTest_Unicode_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JsonParserTest_Unicode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JsonParserTest_Unicode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Globe character. 0xF0 0x9F 0x8C 0x8E in utf8, 0xD83C 0xDF0E in utf16.
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"{\"msg\": \"Hello, \\uD83C\\uDF0E.\"}".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Log::status(&raw const (*this).base.log_).ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        464,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
                rt::temp!(t_5, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<56>(
                    &raw mut gtest_ar,
                    c"\"map begin\\n\" \"string16: msg\\n\" \"string16: Hello, 🌎.\\n\" \"map end\\n\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    c"map begin\nstring16: msg\nstring16: Hello, 🌎.\nmap end\n".as_ptr() as *const [i8; 56],
                    {
                        Log::str_(t_5.p(), &raw const (*this).base.log_);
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        470,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static JsonParserTest_Unicode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_Unicode_Test_test_info_() {
    *JsonParserTest_Unicode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a32);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unicode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                460,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                460,
            ),
            unique_ptr_3a32::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_Unicode_Test>>(TestFactoryImpl::<
                    JsonParserTest_Unicode_Test,
                >::internal_new_66555(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_Unicode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_Unicode_ParseUtf16_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_Unicode_ParseUtf16_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf16_Test),
    pub delete: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf16_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf16_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf16_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf16_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf16_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_Unicode_ParseUtf16_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_Unicode_ParseUtf16_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_Unicode_ParseUtf16_Test_vtable {
        destroy: JsonParserTest_Unicode_ParseUtf16_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_Unicode_ParseUtf16_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_Unicode_ParseUtf16_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_Unicode_ParseUtf16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JsonParserTest_Unicode_ParseUtf16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Globe character. utf8: 0xF0 0x9F 0x8C 0x8E; utf16: 0xD83C 0xDF0E.
        // Crescent moon character. utf8: 0xF0 0x9F 0x8C 0x99; utf16: 0xD83C 0xDF19.

        // We provide the moon with json escape, but the earth as utf16 input.
        // Either way they arrive as utf8 (after decoding in log_.str()).
        rt::local!(json, vector_u16);
        UTF8ToUTF16(json, SpanFrom(c"{\"space\": \"🌎 \\uD83C\\uDF19.\"}".as_ptr()));
        let _json = rt::guard(json);
        ParseJSON_span_const_u16(SpanFrom_T::<u16>(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Log::status(&raw const (*this).base.log_).ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        482,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
                rt::temp!(t_5, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<56>(
                    &raw mut gtest_ar,
                    c"\"map begin\\n\" \"string16: space\\n\" \"string16: 🌎 🌙.\\n\" \"map end\\n\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    c"map begin\nstring16: space\nstring16: 🌎 🌙.\nmap end\n".as_ptr() as *const [i8; 56],
                    {
                        Log::str_(t_5.p(), &raw const (*this).base.log_);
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        488,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static JsonParserTest_Unicode_ParseUtf16_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_Unicode_ParseUtf16_Test_test_info_() {
    *JsonParserTest_Unicode_ParseUtf16_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_df60);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Unicode_ParseUtf16".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_JsonParserTest(),
                SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    473,
                ),
                SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    473,
                ),
                unique_ptr_df60::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_Unicode_ParseUtf16_Test>>(
                        TestFactoryImpl::<JsonParserTest_Unicode_ParseUtf16_Test>::internal_new_24243(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JsonParserTest_Unicode_ParseUtf16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test),
    pub delete: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test),
    pub Setup: unsafe fn(
        *mut JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test_vtable {
        destroy: JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // 0xFFFF is the max codepoint that can be represented as a single \u escape.
        // One way to write this is \uffff, another way is to encode it as a 3 byte
        // UTF-8 sequence (0xef 0xbf 0xbf). Both are equivalent.

        // Example with both ways of encoding code point 0xFFFF in a JSON string.
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            json,
            c"{\"escape\": \"\xef\xbf\xbf or \\uffff\"}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Log::status(&raw const (*this).base.log_).ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        499,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
        // Shows both inputs result in equivalent output once converted to UTF-8.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<57>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: escape\\n\" \"string16: \\xEF\\xBF\\xBF or \\xEF\\xBF\\xBF\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), c"map begin\nstring16: escape\nstring16: \xef\xbf\xbf or \xef\xbf\xbf\nmap end\n".as_ptr() as *const [i8; 57], {
                    Log::str_(t_5.p(), &raw const (*this).base.log_);
                    t_5.live()
                });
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        507,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        // Make an even stronger assertion: The parser represents \xffff as a single
        // UTF-16 char.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, vector_vector_u16);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"2u".as_ptr(),
                    c"log_.raw_log_string16().size()".as_ptr(),
                    &2,
                    &vector_vector_u16::size({
                        Log::raw_log_string16(t_9.p(), &raw const (*this).base.log_);
                        t_9.live()
                    }),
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
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        511,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        rt::local!(expected, vector_u16);
        vector_u16::__Cr_ctor_T_494ed(
            expected,
            initializer_list::<u16> {
                __begin_: &[0xffffu16, b' ' as u16, b'o' as u16, b'r' as u16, b' ' as u16, 0xffff] as *const [u16; 6]
                    as *const u16,
                __size_: 6,
            },
        );
        let _expected = rt::guard(expected);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_13, vector_vector_u16);
                EqHelper::Compare_vector_u16_vector_u16(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"log_.raw_log_string16()[1]".as_ptr(),
                    expected,
                    vector_vector_u16::op_index(
                        {
                            Log::raw_log_string16(t_13.p(), &raw const (*this).base.log_);
                            t_13.live()
                        },
                        1,
                    ),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        513,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test_test_info_() {
    *JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_49b2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unicode_ParseUtf16_SingleEscapeUpToFFFF".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                491,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                491,
            ),
            unique_ptr_49b2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test>,
                >(TestFactoryImpl::<
                    JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test,
                >::internal_new_013b3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_Unicode_ParseUtf16_SingleEscapeUpToFFFF_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_Unicode_ParseUtf8_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_Unicode_ParseUtf8_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf8_Test),
    pub delete: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf8_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf8_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf8_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf8_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_Unicode_ParseUtf8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_Unicode_ParseUtf8_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_Unicode_ParseUtf8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_Unicode_ParseUtf8_Test_vtable {
        destroy: JsonParserTest_Unicode_ParseUtf8_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_Unicode_ParseUtf8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_Unicode_ParseUtf8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_Unicode_ParseUtf8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JsonParserTest_Unicode_ParseUtf8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Used below:
        // гласность - example for 2 byte utf8, Russian word "glasnost"
        // 屋 - example for 3 byte utf8, Chinese word for "house"
        // 🌎 - example for 4 byte utf8: 0xF0 0x9F 0x8C 0x8E; utf16: 0xD83C 0xDF0E.
        // 🌙 - example for escapes: utf8: 0xF0 0x9F 0x8C 0x99; utf16: 0xD83C 0xDF19.

        // We provide the moon with json escape, but the earth as utf8 input.
        // Either way they arrive as utf8 (after decoding in log_.str()).
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            json,
            c"{\"escapes\": \"\\uD83C\\uDF19\",\"2 byte\":\"гласность\",\"3 byte\":\"屋\",\"4 byte\":\"🌎\"}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Log::status(&raw const (*this).base.log_).ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        533,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
                rt::temp!(t_5, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<161>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: escapes\\n\" \"string16: 🌙\\n\" \"string16: 2 byte\\n\" \"string16: гласность\\n\" \"string16: 3 byte\\n\" \"string16: 屋\\n\" \"string16: 4 byte\\n\" \"string16: 🌎\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), c"map begin\nstring16: escapes\nstring16: 🌙\nstring16: 2 byte\nstring16: гласность\nstring16: 3 byte\nstring16: 屋\nstring16: 4 byte\nstring16: 🌎\nmap end\n".as_ptr() as *const [i8; 161], {
                    Log::str_(t_5.p(), &raw const (*this).base.log_);
                    t_5.live()
                });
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        545,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static JsonParserTest_Unicode_ParseUtf8_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_Unicode_ParseUtf8_Test_test_info_() {
    *JsonParserTest_Unicode_ParseUtf8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e7b1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unicode_ParseUtf8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                516,
            ),
            unique_ptr_e7b1::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<JsonParserTest_Unicode_ParseUtf8_Test>>(TestFactoryImpl::<
                        JsonParserTest_Unicode_ParseUtf8_Test,
                    >::internal_new_71f7d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_Unicode_ParseUtf8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_UnprocessedInputRemainsError_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_UnprocessedInputRemainsError_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_UnprocessedInputRemainsError_Test),
    pub delete: unsafe fn(*mut JsonParserTest_UnprocessedInputRemainsError_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_UnprocessedInputRemainsError_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_UnprocessedInputRemainsError_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_UnprocessedInputRemainsError_Test),
    pub Setup:
        unsafe fn(*mut JsonParserTest_UnprocessedInputRemainsError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_UnprocessedInputRemainsError_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_UnprocessedInputRemainsError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_UnprocessedInputRemainsError_Test_vtable {
        destroy: JsonParserTest_UnprocessedInputRemainsError_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_UnprocessedInputRemainsError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_UnprocessedInputRemainsError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_UnprocessedInputRemainsError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JsonParserTest_UnprocessedInputRemainsError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Trailing junk after the valid JSON.
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"{\"foo\": 3.1415} junk".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        let junk_idx = <basic_string<i8>>::find_i8_ptr_usize_const(json, c"junk".as_ptr(), 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"junk_idx".as_ptr(),
                c"std::string::npos".as_ptr(),
                &raw const junk_idx,
                string_npos_.p(),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        552,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, Matcher<Status>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_4.p(), {
                    StatusIs(t_5.p(), error::JSON_PARSER_UNPROCESSED_INPUT_REMAINS, junk_idx);
                    t_5.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_4.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        555,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str_(t_9.p(), &raw const (*this).base.log_);
                        t_9.live()
                    },
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        556,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static JsonParserTest_UnprocessedInputRemainsError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_UnprocessedInputRemainsError_Test_test_info_() {
    *JsonParserTest_UnprocessedInputRemainsError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d97);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnprocessedInputRemainsError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                548,
            ),
            unique_ptr_4d97::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_UnprocessedInputRemainsError_Test>>(
                    TestFactoryImpl::<JsonParserTest_UnprocessedInputRemainsError_Test>::internal_new_ddc95(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_UnprocessedInputRemainsError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

pub unsafe fn MakeNestedJson(ret: *mut basic_string<i8>, depth: i32) {
    <basic_string<i8>>::ctor(ret);
    let _json = rt::guard(ret);
    for _ in 0..depth {
        <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"{\"foo\":".as_ptr());
    }
    <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"42".as_ptr());
    for _ in 0..depth {
        <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"}".as_ptr());
    }
    core::mem::forget(_json);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_StackLimitExceededError_BelowLimit_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_StackLimitExceededError_BelowLimit_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_StackLimitExceededError_BelowLimit_Test),
    pub delete: unsafe fn(*mut JsonParserTest_StackLimitExceededError_BelowLimit_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_StackLimitExceededError_BelowLimit_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_StackLimitExceededError_BelowLimit_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_StackLimitExceededError_BelowLimit_Test),
    pub Setup: unsafe fn(
        *mut JsonParserTest_StackLimitExceededError_BelowLimit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_StackLimitExceededError_BelowLimit_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_StackLimitExceededError_BelowLimit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_StackLimitExceededError_BelowLimit_Test_vtable {
        destroy: JsonParserTest_StackLimitExceededError_BelowLimit_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_StackLimitExceededError_BelowLimit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_StackLimitExceededError_BelowLimit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_StackLimitExceededError_BelowLimit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JsonParserTest_StackLimitExceededError_BelowLimit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // kStackLimit is 300 (see json_parser.cc). First let's
        // try with a small nested example.
        rt::local!(json_3, basic_string<i8>);
        MakeNestedJson(json_3, 3);
        let _json_3 = rt::guard(json_3);
        ParseJSON(SpanFrom_string_ref(json_3), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Log::status(&raw const (*this).base.log_).ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        574,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
                rt::temp!(t_5, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<105>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: foo\\n\" \"map begin\\n\" \"string16: foo\\n\" \"map begin\\n\" \"string16: foo\\n\" \"int: 42\\n\" \"map end\\n\" \"map end\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), c"map begin\nstring16: foo\nmap begin\nstring16: foo\nmap begin\nstring16: foo\nint: 42\nmap end\nmap end\nmap end\n".as_ptr() as *const [i8; 105], {
                    Log::str_(t_5.p(), &raw const (*this).base.log_);
                    t_5.live()
                });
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        586,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static JsonParserTest_StackLimitExceededError_BelowLimit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_StackLimitExceededError_BelowLimit_Test_test_info_() {
    *JsonParserTest_StackLimitExceededError_BelowLimit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_88d5_288d5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackLimitExceededError_BelowLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                569,
            ),
            __Cr_unique_ptr_88d5_288d5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_StackLimitExceededError_BelowLimit_Test>>(
                    TestFactoryImpl::<JsonParserTest_StackLimitExceededError_BelowLimit_Test>::internal_new_7fbd8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_StackLimitExceededError_BelowLimit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_StackLimitExceededError_AtLimit_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_StackLimitExceededError_AtLimit_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_StackLimitExceededError_AtLimit_Test),
    pub delete: unsafe fn(*mut JsonParserTest_StackLimitExceededError_AtLimit_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_StackLimitExceededError_AtLimit_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_StackLimitExceededError_AtLimit_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_StackLimitExceededError_AtLimit_Test),
    pub Setup:
        unsafe fn(*mut JsonParserTest_StackLimitExceededError_AtLimit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_StackLimitExceededError_AtLimit_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_StackLimitExceededError_AtLimit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_StackLimitExceededError_AtLimit_Test_vtable {
        destroy: JsonParserTest_StackLimitExceededError_AtLimit_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_StackLimitExceededError_AtLimit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_StackLimitExceededError_AtLimit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_StackLimitExceededError_AtLimit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JsonParserTest_StackLimitExceededError_AtLimit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Now with kStackLimit (300).
        rt::local!(json_limit, basic_string<i8>);
        MakeNestedJson(json_limit, 300);
        let _json_limit = rt::guard(json_limit);
        ParseJSON(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                <basic_string<i8>>::__Cr_data_2ff9e(json_limit) as *const u8,
                <basic_string<i8>>::__Cr_size_const_a6eef(json_limit),
            ),
            &raw mut (*this).base.log_ as *mut ParserHandler,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        595,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static JsonParserTest_StackLimitExceededError_AtLimit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_StackLimitExceededError_AtLimit_Test_test_info_() {
    *JsonParserTest_StackLimitExceededError_AtLimit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0dbc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackLimitExceededError_AtLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                589,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                589,
            ),
            unique_ptr_0dbc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_StackLimitExceededError_AtLimit_Test>>(
                    TestFactoryImpl::<JsonParserTest_StackLimitExceededError_AtLimit_Test>::internal_new_89088(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_StackLimitExceededError_AtLimit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_StackLimitExceededError_AboveLimit_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_StackLimitExceededError_AboveLimit_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_StackLimitExceededError_AboveLimit_Test),
    pub delete: unsafe fn(*mut JsonParserTest_StackLimitExceededError_AboveLimit_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_StackLimitExceededError_AboveLimit_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_StackLimitExceededError_AboveLimit_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_StackLimitExceededError_AboveLimit_Test),
    pub Setup: unsafe fn(
        *mut JsonParserTest_StackLimitExceededError_AboveLimit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_StackLimitExceededError_AboveLimit_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_StackLimitExceededError_AboveLimit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_StackLimitExceededError_AboveLimit_Test_vtable {
        destroy: JsonParserTest_StackLimitExceededError_AboveLimit_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_StackLimitExceededError_AboveLimit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_StackLimitExceededError_AboveLimit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_StackLimitExceededError_AboveLimit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JsonParserTest_StackLimitExceededError_AboveLimit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Now with kStackLimit + 1 (301) - it exceeds in the innermost instance.
        rt::local!(exceeded, basic_string<i8>);
        MakeNestedJson(exceeded, 301);
        let _exceeded = rt::guard(exceeded);
        ParseJSON(SpanFrom_string_ref(exceeded), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::JSON_PARSER_STACK_LIMIT_EXCEEDED, 7usize.wrapping_mul(301));
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        603,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static JsonParserTest_StackLimitExceededError_AboveLimit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_StackLimitExceededError_AboveLimit_Test_test_info_() {
    *JsonParserTest_StackLimitExceededError_AboveLimit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cb45_9cb45);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackLimitExceededError_AboveLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                598,
            ),
            __Cr_unique_ptr_cb45_9cb45::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_StackLimitExceededError_AboveLimit_Test>>(
                    TestFactoryImpl::<JsonParserTest_StackLimitExceededError_AboveLimit_Test>::internal_new_cc475(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_StackLimitExceededError_AboveLimit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_StackLimitExceededError_WayAboveLimit_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_StackLimitExceededError_WayAboveLimit_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_StackLimitExceededError_WayAboveLimit_Test),
    pub delete: unsafe fn(*mut JsonParserTest_StackLimitExceededError_WayAboveLimit_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_StackLimitExceededError_WayAboveLimit_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_StackLimitExceededError_WayAboveLimit_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_StackLimitExceededError_WayAboveLimit_Test),
    pub Setup: unsafe fn(
        *mut JsonParserTest_StackLimitExceededError_WayAboveLimit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_StackLimitExceededError_WayAboveLimit_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_StackLimitExceededError_WayAboveLimit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_StackLimitExceededError_WayAboveLimit_Test_vtable {
        destroy: JsonParserTest_StackLimitExceededError_WayAboveLimit_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_StackLimitExceededError_WayAboveLimit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_StackLimitExceededError_WayAboveLimit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_StackLimitExceededError_WayAboveLimit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JsonParserTest_StackLimitExceededError_WayAboveLimit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Now way past the limit. Still, the point of exceeding is 301.
        rt::local!(far_out, basic_string<i8>);
        MakeNestedJson(far_out, 320);
        let _far_out = rt::guard(far_out);
        ParseJSON(SpanFrom_string_ref(far_out), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::JSON_PARSER_STACK_LIMIT_EXCEEDED, 7usize.wrapping_mul(301));
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        611,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static JsonParserTest_StackLimitExceededError_WayAboveLimit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_StackLimitExceededError_WayAboveLimit_Test_test_info_() {
    *JsonParserTest_StackLimitExceededError_WayAboveLimit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8fb3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackLimitExceededError_WayAboveLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                606,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                606,
            ),
            unique_ptr_8fb3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JsonParserTest_StackLimitExceededError_WayAboveLimit_Test>,
                >(TestFactoryImpl::<
                    JsonParserTest_StackLimitExceededError_WayAboveLimit_Test,
                >::internal_new_9f680());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_StackLimitExceededError_WayAboveLimit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_NoInputError_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_NoInputError_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_NoInputError_Test),
    pub delete: unsafe fn(*mut JsonParserTest_NoInputError_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_NoInputError_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_NoInputError_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_NoInputError_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_NoInputError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_NoInputError_Test_VTABLE: rt::Const<(rt::VTable<JsonParserTest_NoInputError_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsonParserTest_NoInputError_Test_vtable {
            destroy: JsonParserTest_NoInputError_Test::dtor,
            delete: |p0| unsafe {
                JsonParserTest_NoInputError_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JsonParserTest_NoInputError_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JsonParserTest_NoInputError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JsonParserTest_NoInputError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::JSON_PARSER_NO_INPUT, 0);
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        617,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str_(t_6.p(), &raw const (*this).base.log_);
                        t_6.live()
                    },
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        618,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static JsonParserTest_NoInputError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_NoInputError_Test_test_info_() {
    *JsonParserTest_NoInputError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ce9f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoInputError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                614,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                614,
            ),
            unique_ptr_ce9f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_NoInputError_Test>>(TestFactoryImpl::<
                    JsonParserTest_NoInputError_Test,
                >::internal_new_e7813(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_NoInputError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_InvalidTokenError_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_InvalidTokenError_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_InvalidTokenError_Test),
    pub delete: unsafe fn(*mut JsonParserTest_InvalidTokenError_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_InvalidTokenError_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_InvalidTokenError_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_InvalidTokenError_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_InvalidTokenError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_InvalidTokenError_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_InvalidTokenError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_InvalidTokenError_Test_vtable {
        destroy: JsonParserTest_InvalidTokenError_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_InvalidTokenError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_InvalidTokenError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_InvalidTokenError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JsonParserTest_InvalidTokenError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"|".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::JSON_PARSER_INVALID_TOKEN, 0);
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        624,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str_(t_6.p(), &raw const (*this).base.log_);
                        t_6.live()
                    },
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        625,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static JsonParserTest_InvalidTokenError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_InvalidTokenError_Test_test_info_() {
    *JsonParserTest_InvalidTokenError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eee5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidTokenError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                621,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                621,
            ),
            unique_ptr_eee5::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<JsonParserTest_InvalidTokenError_Test>>(TestFactoryImpl::<
                        JsonParserTest_InvalidTokenError_Test,
                    >::internal_new_1439e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_InvalidTokenError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_InvalidNumberError_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_InvalidNumberError_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_InvalidNumberError_Test),
    pub delete: unsafe fn(*mut JsonParserTest_InvalidNumberError_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_InvalidNumberError_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_InvalidNumberError_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_InvalidNumberError_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_InvalidNumberError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_InvalidNumberError_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_InvalidNumberError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_InvalidNumberError_Test_vtable {
        destroy: JsonParserTest_InvalidNumberError_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_InvalidNumberError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_InvalidNumberError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_InvalidNumberError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JsonParserTest_InvalidNumberError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Mantissa exceeds max (the constant used here is int64_t max).
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"1E9223372036854775807".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::JSON_PARSER_INVALID_NUMBER, 0);
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        632,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str_(t_6.p(), &raw const (*this).base.log_);
                        t_6.live()
                    },
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        633,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static JsonParserTest_InvalidNumberError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_InvalidNumberError_Test_test_info_() {
    *JsonParserTest_InvalidNumberError_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b5ba);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"InvalidNumberError".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_JsonParserTest(),
                SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    628,
                ),
                SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    628,
                ),
                unique_ptr_b5ba::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_InvalidNumberError_Test>>(
                        TestFactoryImpl::<JsonParserTest_InvalidNumberError_Test>::internal_new_68d63(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JsonParserTest_InvalidNumberError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_InvalidStringError_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_InvalidStringError_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_InvalidStringError_Test),
    pub delete: unsafe fn(*mut JsonParserTest_InvalidStringError_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_InvalidStringError_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_InvalidStringError_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_InvalidStringError_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_InvalidStringError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_InvalidStringError_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_InvalidStringError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_InvalidStringError_Test_vtable {
        destroy: JsonParserTest_InvalidStringError_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_InvalidStringError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_InvalidStringError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_InvalidStringError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JsonParserTest_InvalidStringError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // \x22 is an unsupported escape sequence
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"\"foo\\x22\"".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::JSON_PARSER_INVALID_STRING, 0);
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        640,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str_(t_6.p(), &raw const (*this).base.log_);
                        t_6.live()
                    },
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        641,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static JsonParserTest_InvalidStringError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_InvalidStringError_Test_test_info_() {
    *JsonParserTest_InvalidStringError_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f658);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"InvalidStringError".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_JsonParserTest(),
                SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    636,
                ),
                SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    636,
                ),
                unique_ptr_f658::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_InvalidStringError_Test>>(
                        TestFactoryImpl::<JsonParserTest_InvalidStringError_Test>::internal_new_dd9e6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JsonParserTest_InvalidStringError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_UnexpectedArrayEndError_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_UnexpectedArrayEndError_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_UnexpectedArrayEndError_Test),
    pub delete: unsafe fn(*mut JsonParserTest_UnexpectedArrayEndError_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_UnexpectedArrayEndError_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_UnexpectedArrayEndError_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_UnexpectedArrayEndError_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_UnexpectedArrayEndError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_UnexpectedArrayEndError_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_UnexpectedArrayEndError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_UnexpectedArrayEndError_Test_vtable {
        destroy: JsonParserTest_UnexpectedArrayEndError_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_UnexpectedArrayEndError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_UnexpectedArrayEndError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_UnexpectedArrayEndError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JsonParserTest_UnexpectedArrayEndError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"[1,2,]".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::JSON_PARSER_UNEXPECTED_ARRAY_END, 5);
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        648,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str_(t_6.p(), &raw const (*this).base.log_);
                        t_6.live()
                    },
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        649,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static JsonParserTest_UnexpectedArrayEndError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_UnexpectedArrayEndError_Test_test_info_() {
    *JsonParserTest_UnexpectedArrayEndError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_077f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnexpectedArrayEndError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                644,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                644,
            ),
            unique_ptr_077f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_UnexpectedArrayEndError_Test>>(
                    TestFactoryImpl::<JsonParserTest_UnexpectedArrayEndError_Test>::internal_new_08fdc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_UnexpectedArrayEndError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_CommaOrArrayEndExpectedError_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_CommaOrArrayEndExpectedError_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_CommaOrArrayEndExpectedError_Test),
    pub delete: unsafe fn(*mut JsonParserTest_CommaOrArrayEndExpectedError_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_CommaOrArrayEndExpectedError_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_CommaOrArrayEndExpectedError_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_CommaOrArrayEndExpectedError_Test),
    pub Setup:
        unsafe fn(*mut JsonParserTest_CommaOrArrayEndExpectedError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_CommaOrArrayEndExpectedError_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_CommaOrArrayEndExpectedError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_CommaOrArrayEndExpectedError_Test_vtable {
        destroy: JsonParserTest_CommaOrArrayEndExpectedError_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_CommaOrArrayEndExpectedError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_CommaOrArrayEndExpectedError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_CommaOrArrayEndExpectedError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JsonParserTest_CommaOrArrayEndExpectedError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"[1,2 2".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::JSON_PARSER_COMMA_OR_ARRAY_END_EXPECTED, 5);
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        656,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str_(t_6.p(), &raw const (*this).base.log_);
                        t_6.live()
                    },
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        657,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static JsonParserTest_CommaOrArrayEndExpectedError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_CommaOrArrayEndExpectedError_Test_test_info_() {
    *JsonParserTest_CommaOrArrayEndExpectedError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82ea);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CommaOrArrayEndExpectedError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                652,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                652,
            ),
            unique_ptr_82ea::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_CommaOrArrayEndExpectedError_Test>>(
                    TestFactoryImpl::<JsonParserTest_CommaOrArrayEndExpectedError_Test>::internal_new_9dd01(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_CommaOrArrayEndExpectedError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_StringLiteralExpectedError_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_StringLiteralExpectedError_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_StringLiteralExpectedError_Test),
    pub delete: unsafe fn(*mut JsonParserTest_StringLiteralExpectedError_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_StringLiteralExpectedError_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_StringLiteralExpectedError_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_StringLiteralExpectedError_Test),
    pub Setup:
        unsafe fn(*mut JsonParserTest_StringLiteralExpectedError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_StringLiteralExpectedError_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_StringLiteralExpectedError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_StringLiteralExpectedError_Test_vtable {
        destroy: JsonParserTest_StringLiteralExpectedError_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_StringLiteralExpectedError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_StringLiteralExpectedError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_StringLiteralExpectedError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JsonParserTest_StringLiteralExpectedError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // There's an error because the key bar, a string, is not terminated.
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"{\"foo\": 3.1415, \"bar: 31415e-4}".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::JSON_PARSER_STRING_LITERAL_EXPECTED, 16);
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        665,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str_(t_6.p(), &raw const (*this).base.log_);
                        t_6.live()
                    },
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        666,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static JsonParserTest_StringLiteralExpectedError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_StringLiteralExpectedError_Test_test_info_() {
    *JsonParserTest_StringLiteralExpectedError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cfa7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringLiteralExpectedError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                660,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                660,
            ),
            unique_ptr_cfa7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_StringLiteralExpectedError_Test>>(
                    TestFactoryImpl::<JsonParserTest_StringLiteralExpectedError_Test>::internal_new_2bcb0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_StringLiteralExpectedError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_ColonExpectedError_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_ColonExpectedError_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_ColonExpectedError_Test),
    pub delete: unsafe fn(*mut JsonParserTest_ColonExpectedError_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_ColonExpectedError_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_ColonExpectedError_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_ColonExpectedError_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_ColonExpectedError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_ColonExpectedError_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_ColonExpectedError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_ColonExpectedError_Test_vtable {
        destroy: JsonParserTest_ColonExpectedError_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_ColonExpectedError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_ColonExpectedError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_ColonExpectedError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JsonParserTest_ColonExpectedError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"{\"foo\", 42}".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::JSON_PARSER_COLON_EXPECTED, 6);
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        672,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str_(t_6.p(), &raw const (*this).base.log_);
                        t_6.live()
                    },
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        673,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static JsonParserTest_ColonExpectedError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_ColonExpectedError_Test_test_info_() {
    *JsonParserTest_ColonExpectedError_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_bce8);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ColonExpectedError".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_JsonParserTest(),
                SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    669,
                ),
                SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    669,
                ),
                unique_ptr_bce8::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_ColonExpectedError_Test>>(
                        TestFactoryImpl::<JsonParserTest_ColonExpectedError_Test>::internal_new_e8743(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JsonParserTest_ColonExpectedError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_UnexpectedMapEndError_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_UnexpectedMapEndError_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_UnexpectedMapEndError_Test),
    pub delete: unsafe fn(*mut JsonParserTest_UnexpectedMapEndError_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_UnexpectedMapEndError_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_UnexpectedMapEndError_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_UnexpectedMapEndError_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_UnexpectedMapEndError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_UnexpectedMapEndError_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_UnexpectedMapEndError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_UnexpectedMapEndError_Test_vtable {
        destroy: JsonParserTest_UnexpectedMapEndError_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_UnexpectedMapEndError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_UnexpectedMapEndError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_UnexpectedMapEndError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JsonParserTest_UnexpectedMapEndError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"{\"foo\": 42, }".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::JSON_PARSER_UNEXPECTED_MAP_END, 12);
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        680,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str_(t_6.p(), &raw const (*this).base.log_);
                        t_6.live()
                    },
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        681,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static JsonParserTest_UnexpectedMapEndError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_UnexpectedMapEndError_Test_test_info_() {
    *JsonParserTest_UnexpectedMapEndError_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fb47);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"UnexpectedMapEndError".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_JsonParserTest(),
                SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    676,
                ),
                SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    676,
                ),
                unique_ptr_fb47::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_UnexpectedMapEndError_Test>>(
                        TestFactoryImpl::<JsonParserTest_UnexpectedMapEndError_Test>::internal_new_bb8fa(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JsonParserTest_UnexpectedMapEndError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_CommaOrMapEndExpectedError_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_CommaOrMapEndExpectedError_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_CommaOrMapEndExpectedError_Test),
    pub delete: unsafe fn(*mut JsonParserTest_CommaOrMapEndExpectedError_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_CommaOrMapEndExpectedError_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_CommaOrMapEndExpectedError_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_CommaOrMapEndExpectedError_Test),
    pub Setup:
        unsafe fn(*mut JsonParserTest_CommaOrMapEndExpectedError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_CommaOrMapEndExpectedError_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_CommaOrMapEndExpectedError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_CommaOrMapEndExpectedError_Test_vtable {
        destroy: JsonParserTest_CommaOrMapEndExpectedError_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_CommaOrMapEndExpectedError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_CommaOrMapEndExpectedError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_CommaOrMapEndExpectedError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JsonParserTest_CommaOrMapEndExpectedError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The second separator should be a comma.
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"{\"foo\": 3.1415: \"bar\": 0}".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::JSON_PARSER_COMMA_OR_MAP_END_EXPECTED, 14);
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        689,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str_(t_6.p(), &raw const (*this).base.log_);
                        t_6.live()
                    },
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        690,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static JsonParserTest_CommaOrMapEndExpectedError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_CommaOrMapEndExpectedError_Test_test_info_() {
    *JsonParserTest_CommaOrMapEndExpectedError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_816e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CommaOrMapEndExpectedError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_JsonParserTest(),
            SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                684,
            ),
            SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                684,
            ),
            unique_ptr_816e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_CommaOrMapEndExpectedError_Test>>(
                    TestFactoryImpl::<JsonParserTest_CommaOrMapEndExpectedError_Test>::internal_new_974ab(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTest_CommaOrMapEndExpectedError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_ValueExpectedError_Test {
    pub base: JsonParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest_ValueExpectedError_Test_vtable {
    pub destroy: unsafe fn(*mut JsonParserTest_ValueExpectedError_Test),
    pub delete: unsafe fn(*mut JsonParserTest_ValueExpectedError_Test),
    pub SetUp: unsafe fn(*mut JsonParserTest_ValueExpectedError_Test),
    pub TearDown: unsafe fn(*mut JsonParserTest_ValueExpectedError_Test),
    pub TestBody: unsafe fn(*mut JsonParserTest_ValueExpectedError_Test),
    pub Setup: unsafe fn(*mut JsonParserTest_ValueExpectedError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JsonParserTest_ValueExpectedError_Test_VTABLE: rt::Const<(
    rt::VTable<JsonParserTest_ValueExpectedError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTest_ValueExpectedError_Test_vtable {
        destroy: JsonParserTest_ValueExpectedError_Test::dtor,
        delete: |p0| unsafe {
            JsonParserTest_ValueExpectedError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JsonParserTest_ValueExpectedError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JsonParserTest_ValueExpectedError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonParserTest::ctor(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JsonParserTest_ValueExpectedError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"}".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        ParseJSON(SpanFrom_string_ref(json), &raw mut (*this).base.log_ as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIs(t_2.p(), error::JSON_PARSER_VALUE_EXPECTED, 0);
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log_),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        696,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str_(t_6.p(), &raw const (*this).base.log_);
                        t_6.live()
                    },
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        697,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static JsonParserTest_ValueExpectedError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JsonParserTest_ValueExpectedError_Test_test_info_() {
    *JsonParserTest_ValueExpectedError_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_48a3);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ValueExpectedError".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_JsonParserTest(),
                SuiteApiResolver::<JsonParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    693,
                ),
                SuiteApiResolver::<JsonParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    693,
                ),
                unique_ptr_48a3::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JsonParserTest_ValueExpectedError_Test>>(
                        TestFactoryImpl::<JsonParserTest_ValueExpectedError_Test>::internal_new_95c52(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JsonParserTest_ValueExpectedError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JsonParserTest::dtor(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTest<T> {
    pub base: Test,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTest_vtable<T> {
    pub destroy: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub delete: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub SetUp: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub TearDown: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub TestBody: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub Setup: unsafe fn(*mut ConvertJSONToCBORTest<T>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static ConvertJSONToCBORTest_string_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTest_vtable<basic_string<i8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTest_vtable::<basic_string<i8>> {
        destroy: ConvertJSONToCBORTest::<basic_string<i8>>::json_dtor_f48f2,
        delete: |p0| unsafe {
            ConvertJSONToCBORTest::<basic_string<i8>>::json_dtor_f48f2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl ConvertJSONToCBORTest<basic_string<i8>> {
    #[inline]
    pub unsafe fn json_ctor_e04a6(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ConvertJSONToCBORTest_string_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn json_dtor_f48f2(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static ConvertJSONToCBORTest_vector_u8_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTest_vtable<vector_JsType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTest_vtable::<vector_JsType> {
        destroy: ConvertJSONToCBORTest::<vector_JsType>::json_dtor_5a546,
        delete: |p0| unsafe {
            ConvertJSONToCBORTest::<vector_JsType>::json_dtor_5a546(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl ConvertJSONToCBORTest<vector_JsType> {
    #[inline]
    pub unsafe fn json_ctor_7c023(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ConvertJSONToCBORTest_vector_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn json_dtor_5a546(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTest_RoundTripValidJson_Test<gtest_TypeParam_> {
    pub base: ConvertJSONToCBORTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTest_RoundTripValidJson_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut ConvertJSONToCBORTest_RoundTripValidJson_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut ConvertJSONToCBORTest_RoundTripValidJson_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut ConvertJSONToCBORTest_RoundTripValidJson_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut ConvertJSONToCBORTest_RoundTripValidJson_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut ConvertJSONToCBORTest_RoundTripValidJson_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut ConvertJSONToCBORTest_RoundTripValidJson_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static ConvertJSONToCBORTest_RoundTripValidJson_Test_string_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTest_RoundTripValidJson_Test_vtable<basic_string<i8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTest_RoundTripValidJson_Test_vtable::<basic_string<i8>> {
        destroy: ConvertJSONToCBORTest_RoundTripValidJson_Test::<basic_string<i8>>::json_dtor_8b53b,
        delete: |p0| unsafe {
            ConvertJSONToCBORTest_RoundTripValidJson_Test::<basic_string<i8>>::json_dtor_8b53b(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConvertJSONToCBORTest_RoundTripValidJson_Test::<basic_string<i8>>::json_TestBody_b1165,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl ConvertJSONToCBORTest_RoundTripValidJson_Test<basic_string<i8>> {
    #[inline]
    pub unsafe fn json_ctor_774f5(this: *mut Self) {
        ConvertJSONToCBORTest::<basic_string<i8>>::json_ctor_e04a6(
            this as *mut ConvertJSONToCBORTest<basic_string<i8>>,
        );
        (*this).base.base.vptr =
            &raw const ConvertJSONToCBORTest_RoundTripValidJson_Test_string_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn json_TestBody_b1165(this: *mut Self) {
        rt::local!(jsons, array_string_7);
        <basic_string<i8>>::ctor_0(
            &raw mut (*jsons).__elems_ as *mut basic_string<i8>,
            c"{\"msg\":\"Hello, world.\",\"lst\":[1,2,3]}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            (&raw mut (*jsons).__elems_ as *mut basic_string<i8>).add(1),
            c"3.1415".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            (&raw mut (*jsons).__elems_ as *mut basic_string<i8>).add(2),
            c"false".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            (&raw mut (*jsons).__elems_ as *mut basic_string<i8>).add(3),
            c"true".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            (&raw mut (*jsons).__elems_ as *mut basic_string<i8>).add(4),
            c"\"Hello, world.\"".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            (&raw mut (*jsons).__elems_ as *mut basic_string<i8>).add(5),
            c"[1,2,3]".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            (&raw mut (*jsons).__elems_ as *mut basic_string<i8>).add(6),
            c"[]".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _jsons = rt::guard(jsons);
        for json_in in rt::each(array_string_7::begin_const(jsons).__i_, array_string_7::end_const(jsons).__i_) {
            rt::local!(gtest_trace_717, ScopedTrace);
            ScopedTrace::ctor_string_ref(
                gtest_trace_717,
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                717,
                json_in,
            );
            let _gtest_trace_717 = rt::guard(gtest_trace_717);
            rt::local!(json, basic_string<i8>);
            <basic_string<i8>>::ctor___wrap_iter_const_i8_ptr_0(
                json,
                <basic_string<i8>>::__Cr_begin_const_a7072(json_in),
                <basic_string<i8>>::__Cr_end_const_83253(json_in),
                rt::zeroed!(allocator<i8>),
            );
            let _json = rt::guard(json);
            let mut cbor = vector_JsType::new();
            let _cbor = rt::guard(&raw mut cbor);
            let status = ConvertJSONToCBOR(SpanFrom_string_ref(json), &raw mut cbor);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_2, Matcher<Status>);
                    rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                        StatusIsOk(t_2.p());
                        t_2.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            722,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                }
            }
            rt::local!(roundtrip_json, basic_string<i8>);
            <basic_string<i8>>::ctor(roundtrip_json);
            let _roundtrip_json = rt::guard(roundtrip_json);
            let status = ConvertCBORToJSON(SpanFrom_T::<u8>(&raw const cbor), roundtrip_json);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_7, Matcher<Status>);
                    rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<Status>>);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_6.p(), {
                        StatusIsOk(t_7.p());
                        t_7.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            727,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_string_string(
                    &raw mut gtest_ar,
                    c"json".as_ptr(),
                    c"roundtrip_json".as_ptr(),
                    json,
                    roundtrip_json,
                );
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            729,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn json_dtor_8b53b(this: *mut Self) {
        ConvertJSONToCBORTest::<basic_string<i8>>::json_dtor_f48f2(
            this as *mut ConvertJSONToCBORTest<basic_string<i8>>,
        );
    }
}

pub static ConvertJSONToCBORTest_RoundTripValidJson_Test_vector_u8_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTest_RoundTripValidJson_Test_vtable<vector_JsType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTest_RoundTripValidJson_Test_vtable::<vector_JsType> {
        destroy: ConvertJSONToCBORTest_RoundTripValidJson_Test::<vector_JsType>::json_dtor_19e17,
        delete: |p0| unsafe {
            ConvertJSONToCBORTest_RoundTripValidJson_Test::<vector_JsType>::json_dtor_19e17(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConvertJSONToCBORTest_RoundTripValidJson_Test::<vector_JsType>::json_TestBody_5b0a7,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl ConvertJSONToCBORTest_RoundTripValidJson_Test<vector_JsType> {
    #[inline]
    pub unsafe fn json_ctor_3791f(this: *mut Self) {
        ConvertJSONToCBORTest::<vector_JsType>::json_ctor_7c023(this as *mut ConvertJSONToCBORTest<vector_JsType>);
        (*this).base.base.vptr =
            &raw const ConvertJSONToCBORTest_RoundTripValidJson_Test_vector_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn json_TestBody_5b0a7(this: *mut Self) {
        rt::local!(jsons, array_string_7);
        <basic_string<i8>>::ctor_0(
            &raw mut (*jsons).__elems_ as *mut basic_string<i8>,
            c"{\"msg\":\"Hello, world.\",\"lst\":[1,2,3]}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            (&raw mut (*jsons).__elems_ as *mut basic_string<i8>).add(1),
            c"3.1415".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            (&raw mut (*jsons).__elems_ as *mut basic_string<i8>).add(2),
            c"false".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            (&raw mut (*jsons).__elems_ as *mut basic_string<i8>).add(3),
            c"true".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            (&raw mut (*jsons).__elems_ as *mut basic_string<i8>).add(4),
            c"\"Hello, world.\"".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            (&raw mut (*jsons).__elems_ as *mut basic_string<i8>).add(5),
            c"[1,2,3]".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            (&raw mut (*jsons).__elems_ as *mut basic_string<i8>).add(6),
            c"[]".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _jsons = rt::guard(jsons);
        for json_in in rt::each(array_string_7::begin_const(jsons).__i_, array_string_7::end_const(jsons).__i_) {
            rt::local!(gtest_trace_717, ScopedTrace);
            ScopedTrace::ctor_string_ref(
                gtest_trace_717,
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                717,
                json_in,
            );
            let _gtest_trace_717 = rt::guard(gtest_trace_717);
            rt::local!(json, vector_JsType);
            vector_JsType::ctor___wrap_iter_const_i8_ptr_0(
                json,
                <basic_string<i8>>::__Cr_begin_const_a7072(json_in),
                <basic_string<i8>>::__Cr_end_const_83253(json_in),
            );
            let _json = rt::guard(json);
            let mut cbor = vector_JsType::new();
            let _cbor = rt::guard(&raw mut cbor);
            let status = ConvertJSONToCBOR(SpanFrom_T::<u8>(json), &raw mut cbor);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_2, Matcher<Status>);
                    rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                        StatusIsOk(t_2.p());
                        t_2.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            722,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                }
            }
            let mut roundtrip_json = vector_JsType::new();
            let _roundtrip_json = rt::guard(&raw mut roundtrip_json);
            let status = ConvertCBORToJSON_vector_u8_ptr(SpanFrom_T::<u8>(&raw const cbor), &raw mut roundtrip_json);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_7, Matcher<Status>);
                    rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<Status>>);
                    MakePredicateFormatterFromMatcher_Matcher_Status(t_6.p(), {
                        StatusIsOk(t_7.p());
                        t_7.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            727,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_vector_u8_vector_u8(
                    &raw mut gtest_ar,
                    c"json".as_ptr(),
                    c"roundtrip_json".as_ptr(),
                    json,
                    &raw const roundtrip_json,
                );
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            729,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn json_dtor_19e17(this: *mut Self) {
        ConvertJSONToCBORTest::<vector_JsType>::json_dtor_5a546(this as *mut ConvertJSONToCBORTest<vector_JsType>);
    }
}

pub static gtest_ConvertJSONToCBORTest_RoundTripValidJson_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_ConvertJSONToCBORTest_RoundTripValidJson_registered_() {
    *gtest_ConvertJSONToCBORTest_RoundTripValidJson_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<Types_vector_u8_string>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_df732(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 706);
            t_1.live()
        }, c"ConvertJSONToCBORTest".as_ptr(), c"RoundTripValidJson".as_ptr(), 0, {
            GenerateNames::<vector_JsType, basic_string<i8>>(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTest_RoundTripValidJson16_Test<gtest_TypeParam_> {
    pub base: ConvertJSONToCBORTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTest_RoundTripValidJson16_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut ConvertJSONToCBORTest_RoundTripValidJson16_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut ConvertJSONToCBORTest_RoundTripValidJson16_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut ConvertJSONToCBORTest_RoundTripValidJson16_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut ConvertJSONToCBORTest_RoundTripValidJson16_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut ConvertJSONToCBORTest_RoundTripValidJson16_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut ConvertJSONToCBORTest_RoundTripValidJson16_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static ConvertJSONToCBORTest_RoundTripValidJson16_Test_string_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTest_RoundTripValidJson16_Test_vtable<basic_string<i8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTest_RoundTripValidJson16_Test_vtable::<basic_string<i8>> {
        destroy: ConvertJSONToCBORTest_RoundTripValidJson16_Test::<basic_string<i8>>::json_dtor_ab598,
        delete: |p0| unsafe {
            ConvertJSONToCBORTest_RoundTripValidJson16_Test::<basic_string<i8>>::json_dtor_ab598(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConvertJSONToCBORTest_RoundTripValidJson16_Test::<basic_string<i8>>::json_TestBody_4f9e6,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl ConvertJSONToCBORTest_RoundTripValidJson16_Test<basic_string<i8>> {
    #[inline]
    pub unsafe fn json_ctor_64d65(this: *mut Self) {
        ConvertJSONToCBORTest::<basic_string<i8>>::json_ctor_e04a6(
            this as *mut ConvertJSONToCBORTest<basic_string<i8>>,
        );
        (*this).base.base.vptr =
            &raw const ConvertJSONToCBORTest_RoundTripValidJson16_Test_string_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn json_TestBody_4f9e6(this: *mut Self) {
        rt::local!(json16, vector_u16);
        vector_u16::__Cr_ctor_T_494ed(
            json16,
            initializer_list::<u16> {
                __begin_: &[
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
                __size_: 34,
            },
        );
        let _json16 = rt::guard(json16);
        let mut cbor = vector_JsType::new();
        let _cbor = rt::guard(&raw mut cbor);
        let status = ConvertJSONToCBOR_span_const_u16(
            __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_465_12c53(json16),
            &raw mut cbor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        741,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        rt::local!(roundtrip_json, basic_string<i8>);
        <basic_string<i8>>::ctor(roundtrip_json);
        let _roundtrip_json = rt::guard(roundtrip_json);
        let status = ConvertCBORToJSON(SpanFrom_T::<u8>(&raw const cbor), roundtrip_json);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher<Status>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_6.p(), {
                    StatusIsOk(t_7.p());
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            json,
            c"{\"msg\":\"Hello, \\ud83c\\udf0e.\",\"lst\":[1,2,3]}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _json = rt::guard(json);
        rt::local!(expected_json, basic_string<i8>);
        <basic_string<i8>>::ctor___wrap_iter_i8_ptr_0(
            expected_json,
            <basic_string<i8>>::__Cr_begin_97e26(json),
            <basic_string<i8>>::end(json),
            rt::zeroed!(allocator<i8>),
        );
        let _expected_json = rt::guard(expected_json);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_string(
                &raw mut gtest_ar,
                c"expected_json".as_ptr(),
                c"roundtrip_json".as_ptr(),
                expected_json,
                roundtrip_json,
            );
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        750,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn json_dtor_ab598(this: *mut Self) {
        ConvertJSONToCBORTest::<basic_string<i8>>::json_dtor_f48f2(
            this as *mut ConvertJSONToCBORTest<basic_string<i8>>,
        );
    }
}

pub static ConvertJSONToCBORTest_RoundTripValidJson16_Test_vector_u8_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTest_RoundTripValidJson16_Test_vtable<vector_JsType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTest_RoundTripValidJson16_Test_vtable::<vector_JsType> {
        destroy: ConvertJSONToCBORTest_RoundTripValidJson16_Test::<vector_JsType>::json_dtor_e5036,
        delete: |p0| unsafe {
            ConvertJSONToCBORTest_RoundTripValidJson16_Test::<vector_JsType>::json_dtor_e5036(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConvertJSONToCBORTest_RoundTripValidJson16_Test::<vector_JsType>::json_TestBody_2d2bb,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl ConvertJSONToCBORTest_RoundTripValidJson16_Test<vector_JsType> {
    #[inline]
    pub unsafe fn json_ctor_9bc1f(this: *mut Self) {
        ConvertJSONToCBORTest::<vector_JsType>::json_ctor_7c023(this as *mut ConvertJSONToCBORTest<vector_JsType>);
        (*this).base.base.vptr =
            &raw const ConvertJSONToCBORTest_RoundTripValidJson16_Test_vector_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn json_TestBody_2d2bb(this: *mut Self) {
        rt::local!(json16, vector_u16);
        vector_u16::__Cr_ctor_T_494ed(
            json16,
            initializer_list::<u16> {
                __begin_: &[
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
                __size_: 34,
            },
        );
        let _json16 = rt::guard(json16);
        let mut cbor = vector_JsType::new();
        let _cbor = rt::guard(&raw mut cbor);
        let status = ConvertJSONToCBOR_span_const_u16(
            __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_465_12c53(json16),
            &raw mut cbor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_1.p(), {
                    StatusIsOk(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        741,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        let mut roundtrip_json = vector_JsType::new();
        let _roundtrip_json = rt::guard(&raw mut roundtrip_json);
        let status = ConvertCBORToJSON_vector_u8_ptr(SpanFrom_T::<u8>(&raw const cbor), &raw mut roundtrip_json);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher<Status>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_6.p(), {
                    StatusIsOk(t_7.p());
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            json,
            c"{\"msg\":\"Hello, \\ud83c\\udf0e.\",\"lst\":[1,2,3]}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _json = rt::guard(json);
        rt::local!(expected_json, vector_JsType);
        vector_JsType::ctor___wrap_iter_i8_ptr_0(
            expected_json,
            <basic_string<i8>>::__Cr_begin_97e26(json),
            <basic_string<i8>>::end(json),
        );
        let _expected_json = rt::guard(expected_json);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_vector_u8_vector_u8(
                &raw mut gtest_ar,
                c"expected_json".as_ptr(),
                c"roundtrip_json".as_ptr(),
                expected_json,
                &raw const roundtrip_json,
            );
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        750,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn json_dtor_e5036(this: *mut Self) {
        ConvertJSONToCBORTest::<vector_JsType>::json_dtor_5a546(this as *mut ConvertJSONToCBORTest<vector_JsType>);
    }
}

pub static gtest_ConvertJSONToCBORTest_RoundTripValidJson16_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_ConvertJSONToCBORTest_RoundTripValidJson16_registered_() {
    *gtest_ConvertJSONToCBORTest_RoundTripValidJson16_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<Types_vector_u8_string>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_f4ed0(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 733);
            t_1.live()
        }, c"ConvertJSONToCBORTest".as_ptr(), c"RoundTripValidJson16".as_ptr(), 0, {
            GenerateNames::<vector_JsType, basic_string<i8>>(t_3.p());
            t_3.live()
        })
    };
}
