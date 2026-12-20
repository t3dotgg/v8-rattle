// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/dispatch_test.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_90cbb;
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_DomainDispatcher, unique_ptr_Serializable};
use crate::src::copies::lib::__utility::pair::pair_span_const_u8_span_const_u8;
use crate::src::copies::lib::__vector::vector::{vector_i32, vector_pair_span_const_u8_span_const_u8, vector_u8};
use crate::src::copies::lib::initializer_list::initializer_list_pair_span_const_u8_span_const_u8;
use crate::src::copies::lib::span::span_const_u8;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_659a_712_0659a, __Cr_unique_ptr_1227_f1227, __Cr_unique_ptr_25a5_525a5,
    __Cr_unique_ptr_70c9_770c9, __Cr_unique_ptr_ec85_dec85, make_unique_1023, make_unique_250a, make_unique_26f3,
    make_unique_2dbd, make_unique_3000, make_unique_333b, make_unique_3b7e, make_unique_408b, make_unique_4cb8,
    make_unique_656b, make_unique_6731, make_unique_7e18, make_unique_85ae, make_unique_9124, make_unique_9460,
    make_unique_9b1a, make_unique_TestDomain_TestChannel_ptr_0, make_unique_bb4e, make_unique_bb55, make_unique_bb8a,
    make_unique_d8e3, make_unique_d920, make_unique_d984, make_unique_e998, make_unique_febf, unique_ptr_1b9a,
    unique_ptr_305f, unique_ptr_3fb6, unique_ptr_4a78, unique_ptr_4dc9, unique_ptr_6b7a, unique_ptr_6c59,
    unique_ptr_7cb1, unique_ptr_7e8e, unique_ptr_8ed6, unique_ptr_9551, unique_ptr_9699, unique_ptr_9927,
    unique_ptr_9e1b, unique_ptr_be1a, unique_ptr_c526, unique_ptr_cbf0, unique_ptr_d893, unique_ptr_ded1,
    unique_ptr_e35e, unique_ptr_febd,
};
use crate::test_::unittests::copies::lib::array::{array_string_2, array_string_4};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAre_i32, MakePredicateFormatterFromMatcher_411e,
    MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32, MakePredicateFormatterFromMatcher_eeb3,
    PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32, PredicateFormatterFromMatcher_c883,
    PredicateFormatterFromMatcher_e2cd, StartsWith_i8_array, testing_ElementsAre_i8_array_i8_array_ref_5549_81bee,
    testing_ElementsAre_i8_array_i8_array_ref_5549_bb964,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher_StartsWithMatcher_string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_Test, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};
use crate::third_party::inspector_protocol::crdtp::cbor::{
    CBORTokenizer, EncodeIndefiniteLengthMapStart, EncodeInt32, EncodeStop, EncodeString8, EnvelopeEncoder,
    cbor_token_tag,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    CreateErrorNotification, CreateErrorResponse, CreateNotification, CreateResponse, DispatchResponse, Dispatchable,
    DomainDispatcher, UberDispatcher, dispatch_code,
};
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::json::{ConvertCBORToJSON, ConvertJSONToCBOR};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{SpanFrom, SpanFrom_string_ref, SpanFrom_vector_u8_void};
use crate::third_party::inspector_protocol::crdtp::status::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_OK_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_OK_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchResponseTest_OK_Test),
    pub delete: unsafe fn(*mut DispatchResponseTest_OK_Test),
    pub SetUp: unsafe fn(*mut DispatchResponseTest_OK_Test),
    pub TearDown: unsafe fn(*mut DispatchResponseTest_OK_Test),
    pub TestBody: unsafe fn(*mut DispatchResponseTest_OK_Test),
    pub Setup: unsafe fn(*mut DispatchResponseTest_OK_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchResponseTest_OK_Test_VTABLE: rt::Const<(rt::VTable<DispatchResponseTest_OK_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DispatchResponseTest_OK_Test_vtable {
            destroy: DispatchResponseTest_OK_Test::dtor,
            delete: |p0| unsafe {
                DispatchResponseTest_OK_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DispatchResponseTest_OK_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DispatchResponseTest_OK_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DispatchResponseTest_OK_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1, DispatchResponse);
                EqHelper::Compare_DispatchCode_DispatchCode(
                    &raw mut gtest_ar,
                    c"DispatchCode::SUCCESS".as_ptr(),
                    c"DispatchResponse::Success().Code()".as_ptr(),
                    &dispatch_code::SUCCESS,
                    &DispatchResponse::Code({
                        DispatchResponse::Success(t_1.p());
                        t_1.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        19,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_5, DispatchResponse);
                DispatchResponse::Success(t_5.p());
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DispatchResponse::IsSuccess(t_5.live())),
                    expected_result: true,
                }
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        20,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DispatchResponse::Success().IsSuccess()".as_ptr(),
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

pub static DispatchResponseTest_OK_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DispatchResponseTest_OK_Test_test_info_() {
    *DispatchResponseTest_OK_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ded1);
        string::ctor_0(t_1.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OK".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                18,
            ),
            unique_ptr_ded1::release({
                *t_4.p() = __Cr_make_unique_659a_712_0659a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTest_OK_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_ServerError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_ServerError_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchResponseTest_ServerError_Test),
    pub delete: unsafe fn(*mut DispatchResponseTest_ServerError_Test),
    pub SetUp: unsafe fn(*mut DispatchResponseTest_ServerError_Test),
    pub TearDown: unsafe fn(*mut DispatchResponseTest_ServerError_Test),
    pub TestBody: unsafe fn(*mut DispatchResponseTest_ServerError_Test),
    pub Setup: unsafe fn(*mut DispatchResponseTest_ServerError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchResponseTest_ServerError_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchResponseTest_ServerError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchResponseTest_ServerError_Test_vtable {
        destroy: DispatchResponseTest_ServerError_Test::dtor,
        delete: |p0| unsafe {
            DispatchResponseTest_ServerError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchResponseTest_ServerError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchResponseTest_ServerError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DispatchResponseTest_ServerError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut error = rt::room!(DispatchResponse);
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"Oops!".as_ptr(), rt::zeroed!(allocator_i8));
            DispatchResponse::ServerError(&raw mut error, t_1.live());
        }
        let _error = rt::guard(&raw mut error);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DispatchResponse::IsSuccess(&raw const error)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        25,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"error.IsSuccess()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_DispatchCode_DispatchCode(
                &raw mut gtest_ar,
                c"DispatchCode::SERVER_ERROR".as_ptr(),
                c"error.Code()".as_ptr(),
                &dispatch_code::SERVER_ERROR,
                &DispatchResponse::Code(&raw const error),
            );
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_08ebe(
                &raw mut gtest_ar,
                c"\"Oops!\"".as_ptr(),
                c"error.Message()".as_ptr(),
                c"Oops!".as_ptr() as *const [i8; 6],
                DispatchResponse::Message(&raw const error),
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static DispatchResponseTest_ServerError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DispatchResponseTest_ServerError_Test_test_info_() {
    *DispatchResponseTest_ServerError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ed6);
        string::ctor_0(t_1.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ServerError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                23,
            ),
            unique_ptr_8ed6::release({
                *t_4.p() = make_unique_d984();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTest_ServerError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_SessionNotFound_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_SessionNotFound_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchResponseTest_SessionNotFound_Test),
    pub delete: unsafe fn(*mut DispatchResponseTest_SessionNotFound_Test),
    pub SetUp: unsafe fn(*mut DispatchResponseTest_SessionNotFound_Test),
    pub TearDown: unsafe fn(*mut DispatchResponseTest_SessionNotFound_Test),
    pub TestBody: unsafe fn(*mut DispatchResponseTest_SessionNotFound_Test),
    pub Setup: unsafe fn(*mut DispatchResponseTest_SessionNotFound_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchResponseTest_SessionNotFound_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchResponseTest_SessionNotFound_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchResponseTest_SessionNotFound_Test_vtable {
        destroy: DispatchResponseTest_SessionNotFound_Test::dtor,
        delete: |p0| unsafe {
            DispatchResponseTest_SessionNotFound_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchResponseTest_SessionNotFound_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchResponseTest_SessionNotFound_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DispatchResponseTest_SessionNotFound_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut error = rt::room!(DispatchResponse);
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"OMG!".as_ptr(), rt::zeroed!(allocator_i8));
            DispatchResponse::SessionNotFound(&raw mut error, t_1.live());
        }
        let _error = rt::guard(&raw mut error);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DispatchResponse::IsSuccess(&raw const error)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        32,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"error.IsSuccess()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_DispatchCode_DispatchCode(
                &raw mut gtest_ar,
                c"DispatchCode::SESSION_NOT_FOUND".as_ptr(),
                c"error.Code()".as_ptr(),
                &dispatch_code::SESSION_NOT_FOUND,
                &DispatchResponse::Code(&raw const error),
            );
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_45dff(
                &raw mut gtest_ar,
                c"\"OMG!\"".as_ptr(),
                c"error.Message()".as_ptr(),
                c"OMG!".as_ptr() as *const [i8; 5],
                DispatchResponse::Message(&raw const error),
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static DispatchResponseTest_SessionNotFound_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DispatchResponseTest_SessionNotFound_Test_test_info_() {
    *DispatchResponseTest_SessionNotFound_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cbf0);
        string::ctor_0(t_1.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SessionNotFound".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                30,
            ),
            unique_ptr_cbf0::release({
                *t_4.p() = make_unique_e998();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTest_SessionNotFound_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_InternalError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_InternalError_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchResponseTest_InternalError_Test),
    pub delete: unsafe fn(*mut DispatchResponseTest_InternalError_Test),
    pub SetUp: unsafe fn(*mut DispatchResponseTest_InternalError_Test),
    pub TearDown: unsafe fn(*mut DispatchResponseTest_InternalError_Test),
    pub TestBody: unsafe fn(*mut DispatchResponseTest_InternalError_Test),
    pub Setup: unsafe fn(*mut DispatchResponseTest_InternalError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchResponseTest_InternalError_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchResponseTest_InternalError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchResponseTest_InternalError_Test_vtable {
        destroy: DispatchResponseTest_InternalError_Test::dtor,
        delete: |p0| unsafe {
            DispatchResponseTest_InternalError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchResponseTest_InternalError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchResponseTest_InternalError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DispatchResponseTest_InternalError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut error = rt::room!(DispatchResponse);
        DispatchResponse::InternalError(&raw mut error);
        let _error = rt::guard(&raw mut error);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DispatchResponse::IsSuccess(&raw const error)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        39,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"error.IsSuccess()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_DispatchCode_DispatchCode(
                &raw mut gtest_ar,
                c"DispatchCode::INTERNAL_ERROR".as_ptr(),
                c"error.Code()".as_ptr(),
                &dispatch_code::INTERNAL_ERROR,
                &DispatchResponse::Code(&raw const error),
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_37024(
                &raw mut gtest_ar,
                c"\"Internal error\"".as_ptr(),
                c"error.Message()".as_ptr(),
                c"Internal error".as_ptr() as *const [i8; 15],
                DispatchResponse::Message(&raw const error),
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static DispatchResponseTest_InternalError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DispatchResponseTest_InternalError_Test_test_info_() {
    *DispatchResponseTest_InternalError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_be1a);
        string::ctor_0(t_1.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                37,
            ),
            unique_ptr_be1a::release({
                *t_4.p() = make_unique_9b1a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTest_InternalError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_InvalidParams_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_InvalidParams_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchResponseTest_InvalidParams_Test),
    pub delete: unsafe fn(*mut DispatchResponseTest_InvalidParams_Test),
    pub SetUp: unsafe fn(*mut DispatchResponseTest_InvalidParams_Test),
    pub TearDown: unsafe fn(*mut DispatchResponseTest_InvalidParams_Test),
    pub TestBody: unsafe fn(*mut DispatchResponseTest_InvalidParams_Test),
    pub Setup: unsafe fn(*mut DispatchResponseTest_InvalidParams_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchResponseTest_InvalidParams_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchResponseTest_InvalidParams_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchResponseTest_InvalidParams_Test_vtable {
        destroy: DispatchResponseTest_InvalidParams_Test::dtor,
        delete: |p0| unsafe {
            DispatchResponseTest_InvalidParams_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchResponseTest_InvalidParams_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchResponseTest_InvalidParams_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DispatchResponseTest_InvalidParams_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut error = rt::room!(DispatchResponse);
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"too cool".as_ptr(), rt::zeroed!(allocator_i8));
            DispatchResponse::InvalidParams(&raw mut error, t_1.live());
        }
        let _error = rt::guard(&raw mut error);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DispatchResponse::IsSuccess(&raw const error)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        46,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"error.IsSuccess()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_DispatchCode_DispatchCode(
                &raw mut gtest_ar,
                c"DispatchCode::INVALID_PARAMS".as_ptr(),
                c"error.Code()".as_ptr(),
                &dispatch_code::INVALID_PARAMS,
                &DispatchResponse::Code(&raw const error),
            );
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_e7bc5(
                &raw mut gtest_ar,
                c"\"too cool\"".as_ptr(),
                c"error.Message()".as_ptr(),
                c"too cool".as_ptr() as *const [i8; 9],
                DispatchResponse::Message(&raw const error),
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static DispatchResponseTest_InvalidParams_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DispatchResponseTest_InvalidParams_Test_test_info_() {
    *DispatchResponseTest_InvalidParams_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e1b);
        string::ctor_0(t_1.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidParams".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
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
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                44,
            ),
            unique_ptr_9e1b::release({
                *t_4.p() = make_unique_3b7e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTest_InvalidParams_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_FallThrough_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_FallThrough_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchResponseTest_FallThrough_Test),
    pub delete: unsafe fn(*mut DispatchResponseTest_FallThrough_Test),
    pub SetUp: unsafe fn(*mut DispatchResponseTest_FallThrough_Test),
    pub TearDown: unsafe fn(*mut DispatchResponseTest_FallThrough_Test),
    pub TestBody: unsafe fn(*mut DispatchResponseTest_FallThrough_Test),
    pub Setup: unsafe fn(*mut DispatchResponseTest_FallThrough_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchResponseTest_FallThrough_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchResponseTest_FallThrough_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchResponseTest_FallThrough_Test_vtable {
        destroy: DispatchResponseTest_FallThrough_Test::dtor,
        delete: |p0| unsafe {
            DispatchResponseTest_FallThrough_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchResponseTest_FallThrough_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchResponseTest_FallThrough_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DispatchResponseTest_FallThrough_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut error = rt::room!(DispatchResponse);
        DispatchResponse::FallThrough(&raw mut error);
        let _error = rt::guard(&raw mut error);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DispatchResponse::IsSuccess(&raw const error)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        53,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"error.IsSuccess()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DispatchResponse::IsFallThrough(&raw const error)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        54,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"error.IsFallThrough()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_DispatchCode_DispatchCode(
                &raw mut gtest_ar,
                c"DispatchCode::FALL_THROUGH".as_ptr(),
                c"error.Code()".as_ptr(),
                &dispatch_code::FALL_THROUGH,
                &DispatchResponse::Code(&raw const error),
            );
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static DispatchResponseTest_FallThrough_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DispatchResponseTest_FallThrough_Test_test_info_() {
    *DispatchResponseTest_FallThrough_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d893);
        string::ctor_0(t_1.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FallThrough".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                51,
            ),
            unique_ptr_d893::release({
                *t_4.p() = make_unique_408b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTest_FallThrough_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_FallThroughWithAssociatedData_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTest_FallThroughWithAssociatedData_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchResponseTest_FallThroughWithAssociatedData_Test),
    pub delete: unsafe fn(*mut DispatchResponseTest_FallThroughWithAssociatedData_Test),
    pub SetUp: unsafe fn(*mut DispatchResponseTest_FallThroughWithAssociatedData_Test),
    pub TearDown: unsafe fn(*mut DispatchResponseTest_FallThroughWithAssociatedData_Test),
    pub TestBody: unsafe fn(*mut DispatchResponseTest_FallThroughWithAssociatedData_Test),
    pub Setup: unsafe fn(
        *mut DispatchResponseTest_FallThroughWithAssociatedData_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchResponseTest_FallThroughWithAssociatedData_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchResponseTest_FallThroughWithAssociatedData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchResponseTest_FallThroughWithAssociatedData_Test_vtable {
        destroy: DispatchResponseTest_FallThroughWithAssociatedData_Test::dtor,
        delete: |p0| unsafe {
            DispatchResponseTest_FallThroughWithAssociatedData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchResponseTest_FallThroughWithAssociatedData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchResponseTest_FallThroughWithAssociatedData_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DispatchResponseTest_FallThroughWithAssociatedData_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut fall_through = rt::room!(DispatchResponse);
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"some details".as_ptr(), rt::zeroed!(allocator_i8));
            DispatchResponse::FallThrough_string(&raw mut fall_through, t_1.live());
        }
        let _fall_through = rt::guard(&raw mut fall_through);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DispatchResponse::IsSuccess(&raw const fall_through)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        60,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fall_through.IsSuccess()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DispatchResponse::IsFallThrough(&raw const fall_through)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        61,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fall_through.IsFallThrough()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_DispatchCode_DispatchCode(
                &raw mut gtest_ar,
                c"DispatchCode::FALL_THROUGH".as_ptr(),
                c"fall_through.Code()".as_ptr(),
                &dispatch_code::FALL_THROUGH,
                &DispatchResponse::Code(&raw const fall_through),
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_802f4(
                &raw mut gtest_ar,
                c"\"some details\"".as_ptr(),
                c"fall_through.Message()".as_ptr(),
                c"some details".as_ptr() as *const [i8; 13],
                DispatchResponse::Message(&raw const fall_through),
            );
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static DispatchResponseTest_FallThroughWithAssociatedData_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DispatchResponseTest_FallThroughWithAssociatedData_Test_test_info_() {
    *DispatchResponseTest_FallThroughWithAssociatedData_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c59);
        string::ctor_0(t_1.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FallThroughWithAssociatedData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                58,
            ),
            unique_ptr_6c59::release({
                *t_4.p() = make_unique_d920();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTest_FallThroughWithAssociatedData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMustBeAnObject_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMustBeAnObject_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchableTest_MessageMustBeAnObject_Test),
    pub delete: unsafe fn(*mut DispatchableTest_MessageMustBeAnObject_Test),
    pub SetUp: unsafe fn(*mut DispatchableTest_MessageMustBeAnObject_Test),
    pub TearDown: unsafe fn(*mut DispatchableTest_MessageMustBeAnObject_Test),
    pub TestBody: unsafe fn(*mut DispatchableTest_MessageMustBeAnObject_Test),
    pub Setup: unsafe fn(*mut DispatchableTest_MessageMustBeAnObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchableTest_MessageMustBeAnObject_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchableTest_MessageMustBeAnObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchableTest_MessageMustBeAnObject_Test_vtable {
        destroy: DispatchableTest_MessageMustBeAnObject_Test::dtor,
        delete: |p0| unsafe {
            DispatchableTest_MessageMustBeAnObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchableTest_MessageMustBeAnObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchableTest_MessageMustBeAnObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DispatchableTest_MessageMustBeAnObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Provide no input whatsoever.
        let empty_span = span_const_u8::new();
        rt::large!(empty, Dispatchable);
        Dispatchable::ctor(
            empty,
            empty_span,
            string_view::__Cr_new_41bb1(),
            &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        let _empty = rt::guard(empty);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(empty)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        73,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"empty.ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, DispatchResponse);
                EqHelper::Compare_DispatchCode_DispatchCode(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"empty.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::Code({
                        Dispatchable::DispatchError(t_5.p(), empty);
                        t_5.live()
                    }),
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, DispatchResponse);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_c0319(
                    &raw mut gtest_ar,
                    c"\"Message must be an object\"".as_ptr(),
                    c"empty.DispatchError().Message()".as_ptr(),
                    c"Message must be an object".as_ptr() as *const [i8; 26],
                    DispatchResponse::Message({
                        Dispatchable::DispatchError(t_9.p(), empty);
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
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static DispatchableTest_MessageMustBeAnObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DispatchableTest_MessageMustBeAnObject_Test_test_info_() {
    *DispatchableTest_MessageMustBeAnObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4dc9);
        string::ctor_0(t_1.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MessageMustBeAnObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                69,
            ),
            unique_ptr_4dc9::release({
                *t_4.p() = make_unique_bb8a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTest_MessageMustBeAnObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMustHaveIntegerIdProperty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMustHaveIntegerIdProperty_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchableTest_MessageMustHaveIntegerIdProperty_Test),
    pub delete: unsafe fn(*mut DispatchableTest_MessageMustHaveIntegerIdProperty_Test),
    pub SetUp: unsafe fn(*mut DispatchableTest_MessageMustHaveIntegerIdProperty_Test),
    pub TearDown: unsafe fn(*mut DispatchableTest_MessageMustHaveIntegerIdProperty_Test),
    pub TestBody: unsafe fn(*mut DispatchableTest_MessageMustHaveIntegerIdProperty_Test),
    pub Setup: unsafe fn(
        *mut DispatchableTest_MessageMustHaveIntegerIdProperty_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchableTest_MessageMustHaveIntegerIdProperty_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchableTest_MessageMustHaveIntegerIdProperty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchableTest_MessageMustHaveIntegerIdProperty_Test_vtable {
        destroy: DispatchableTest_MessageMustHaveIntegerIdProperty_Test::dtor,
        delete: |p0| unsafe {
            DispatchableTest_MessageMustHaveIntegerIdProperty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchableTest_MessageMustHaveIntegerIdProperty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchableTest_MessageMustHaveIntegerIdProperty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DispatchableTest_MessageMustHaveIntegerIdProperty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Construct an empty map inside of an envelope.
        let mut cbor = vector_u8::new();
        let _cbor = rt::guard(&raw mut cbor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ConvertJSONToCBOR(SpanFrom(c"{}".as_ptr()), &raw mut cbor).ok(),
                ),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        81,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"json::ConvertJSONToCBOR(SpanFrom(\"{}\"), &cbor).ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::large!(dispatchable, Dispatchable);
        Dispatchable::ctor(
            dispatchable,
            SpanFrom_vector_u8_void(&raw const cbor),
            string_view::__Cr_new_41bb1(),
            &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        let _dispatchable = rt::guard(dispatchable);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        83,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::HasCallId(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        84,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_13, DispatchResponse);
                EqHelper::Compare_DispatchCode_DispatchCode(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::Code({
                        Dispatchable::DispatchError(t_13.p(), dispatchable);
                        t_13.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, DispatchResponse);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_9e890(
                    &raw mut gtest_ar,
                    c"\"Message must have integer 'id' property\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    c"Message must have integer 'id' property".as_ptr() as *const [i8; 40],
                    DispatchResponse::Message({
                        Dispatchable::DispatchError(t_17.p(), dispatchable);
                        t_17.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static DispatchableTest_MessageMustHaveIntegerIdProperty_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DispatchableTest_MessageMustHaveIntegerIdProperty_Test_test_info_() {
    *DispatchableTest_MessageMustHaveIntegerIdProperty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9927);
        string::ctor_0(t_1.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MessageMustHaveIntegerIdProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                78,
            ),
            unique_ptr_9927::release({
                *t_4.p() = make_unique_d8e3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTest_MessageMustHaveIntegerIdProperty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test),
    pub delete: unsafe fn(*mut DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test),
    pub SetUp: unsafe fn(*mut DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test),
    pub TearDown: unsafe fn(*mut DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test),
    pub TestBody: unsafe fn(*mut DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test),
    pub Setup: unsafe fn(
        *mut DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test_vtable {
        destroy: DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test::dtor,
        delete: |p0| unsafe {
            DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This time we set the id property, but fail to make it an int32.
        let mut cbor = vector_u8::new();
        let _cbor = rt::guard(&raw mut cbor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ConvertJSONToCBOR(SpanFrom(c"{\"id\":\"foo\"}".as_ptr()), &raw mut cbor).ok(),
                ),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        94,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"json::ConvertJSONToCBOR(SpanFrom(\"{\\\"id\\\":\\\"foo\\\"}\"), &cbor).ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::large!(dispatchable, Dispatchable);
        Dispatchable::ctor(
            dispatchable,
            SpanFrom_vector_u8_void(&raw const cbor),
            string_view::__Cr_new_41bb1(),
            &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        let _dispatchable = rt::guard(dispatchable);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        96,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::HasCallId(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        97,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_13, DispatchResponse);
                EqHelper::Compare_DispatchCode_DispatchCode(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::Code({
                        Dispatchable::DispatchError(t_13.p(), dispatchable);
                        t_13.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, DispatchResponse);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_9e890(
                    &raw mut gtest_ar,
                    c"\"Message must have integer 'id' property\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    c"Message must have integer 'id' property".as_ptr() as *const [i8; 40],
                    DispatchResponse::Message({
                        Dispatchable::DispatchError(t_17.p(), dispatchable);
                        t_17.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test_test_info_() {
    *DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7e8e);
        string::ctor_0(t_1.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MessageMustHaveIntegerIdProperty_IncorrectType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                90,
            ),
            unique_ptr_7e8e::release({
                *t_4.p() = make_unique_333b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTest_MessageMustHaveIntegerIdProperty_IncorrectType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMustHaveStringMethodProperty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMustHaveStringMethodProperty_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchableTest_MessageMustHaveStringMethodProperty_Test),
    pub delete: unsafe fn(*mut DispatchableTest_MessageMustHaveStringMethodProperty_Test),
    pub SetUp: unsafe fn(*mut DispatchableTest_MessageMustHaveStringMethodProperty_Test),
    pub TearDown: unsafe fn(*mut DispatchableTest_MessageMustHaveStringMethodProperty_Test),
    pub TestBody: unsafe fn(*mut DispatchableTest_MessageMustHaveStringMethodProperty_Test),
    pub Setup: unsafe fn(
        *mut DispatchableTest_MessageMustHaveStringMethodProperty_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchableTest_MessageMustHaveStringMethodProperty_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchableTest_MessageMustHaveStringMethodProperty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchableTest_MessageMustHaveStringMethodProperty_Test_vtable {
        destroy: DispatchableTest_MessageMustHaveStringMethodProperty_Test::dtor,
        delete: |p0| unsafe {
            DispatchableTest_MessageMustHaveStringMethodProperty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchableTest_MessageMustHaveStringMethodProperty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchableTest_MessageMustHaveStringMethodProperty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DispatchableTest_MessageMustHaveStringMethodProperty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This time we set the id property, but not the method property.
        let mut cbor = vector_u8::new();
        let _cbor = rt::guard(&raw mut cbor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ConvertJSONToCBOR(SpanFrom(c"{\"id\":42}".as_ptr()), &raw mut cbor).ok(),
                ),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        106,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"json::ConvertJSONToCBOR(SpanFrom(\"{\\\"id\\\":42}\"), &cbor).ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::large!(dispatchable, Dispatchable);
        Dispatchable::ctor(
            dispatchable,
            SpanFrom_vector_u8_void(&raw const cbor),
            string_view::__Cr_new_41bb1(),
            &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        let _dispatchable = rt::guard(dispatchable);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        108,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::HasCallId(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        109,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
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
            {
                rt::temp!(t_13, DispatchResponse);
                EqHelper::Compare_DispatchCode_DispatchCode(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::Code({
                        Dispatchable::DispatchError(t_13.p(), dispatchable);
                        t_13.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, DispatchResponse);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_0eda9(
                    &raw mut gtest_ar,
                    c"\"Message must have string 'method' property\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    c"Message must have string 'method' property".as_ptr() as *const [i8; 43],
                    DispatchResponse::Message({
                        Dispatchable::DispatchError(t_17.p(), dispatchable);
                        t_17.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static DispatchableTest_MessageMustHaveStringMethodProperty_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DispatchableTest_MessageMustHaveStringMethodProperty_Test_test_info_() {
    *DispatchableTest_MessageMustHaveStringMethodProperty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1b9a);
        string::ctor_0(t_1.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MessageMustHaveStringMethodProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                103,
            ),
            unique_ptr_1b9a::release({
                *t_4.p() = make_unique_85ae();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTest_MessageMustHaveStringMethodProperty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test),
    pub delete: unsafe fn(*mut DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test),
    pub SetUp: unsafe fn(*mut DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test),
    pub TearDown: unsafe fn(*mut DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test),
    pub TestBody: unsafe fn(*mut DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test),
    pub Setup: unsafe fn(
        *mut DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test_vtable {
        destroy: DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test::dtor,
        delete: |p0| unsafe {
            DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This time we set the method property, but fail to make it a string.
        let mut cbor = vector_u8::new();
        let _cbor = rt::guard(&raw mut cbor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ConvertJSONToCBOR(SpanFrom(c"{\"id\":42,\"method\":42}".as_ptr()), &raw mut cbor).ok(),
                ),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        120,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"json::ConvertJSONToCBOR(SpanFrom(\"{\\\"id\\\":42,\\\"method\\\":42}\"), &cbor) .ok()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::large!(dispatchable, Dispatchable);
        Dispatchable::ctor(
            dispatchable,
            SpanFrom_vector_u8_void(&raw const cbor),
            string_view::__Cr_new_41bb1(),
            &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        let _dispatchable = rt::guard(dispatchable);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        122,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::HasCallId(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        123,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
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
            {
                rt::temp!(t_13, DispatchResponse);
                EqHelper::Compare_DispatchCode_DispatchCode(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::Code({
                        Dispatchable::DispatchError(t_13.p(), dispatchable);
                        t_13.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, DispatchResponse);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_0eda9(
                    &raw mut gtest_ar,
                    c"\"Message must have string 'method' property\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    c"Message must have string 'method' property".as_ptr() as *const [i8; 43],
                    DispatchResponse::Message({
                        Dispatchable::DispatchError(t_17.p(), dispatchable);
                        t_17.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test_test_info_() {
    *DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_70c9_770c9);
        string::ctor_0(t_1.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MessageMustHaveStringMethodProperty_IncorrectType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                115,
            ),
            __Cr_unique_ptr_70c9_770c9::release({
                *t_4.p() = make_unique_9124();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTest_MessageMustHaveStringMethodProperty_IncorrectType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMayHaveStringSessionIdProperty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMayHaveStringSessionIdProperty_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchableTest_MessageMayHaveStringSessionIdProperty_Test),
    pub delete: unsafe fn(*mut DispatchableTest_MessageMayHaveStringSessionIdProperty_Test),
    pub SetUp: unsafe fn(*mut DispatchableTest_MessageMayHaveStringSessionIdProperty_Test),
    pub TearDown: unsafe fn(*mut DispatchableTest_MessageMayHaveStringSessionIdProperty_Test),
    pub TestBody: unsafe fn(*mut DispatchableTest_MessageMayHaveStringSessionIdProperty_Test),
    pub Setup: unsafe fn(
        *mut DispatchableTest_MessageMayHaveStringSessionIdProperty_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchableTest_MessageMayHaveStringSessionIdProperty_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchableTest_MessageMayHaveStringSessionIdProperty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchableTest_MessageMayHaveStringSessionIdProperty_Test_vtable {
        destroy: DispatchableTest_MessageMayHaveStringSessionIdProperty_Test::dtor,
        delete: |p0| unsafe {
            DispatchableTest_MessageMayHaveStringSessionIdProperty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchableTest_MessageMayHaveStringSessionIdProperty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchableTest_MessageMayHaveStringSessionIdProperty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DispatchableTest_MessageMayHaveStringSessionIdProperty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This time, the session id is an int but it should be a string. Method and
        // call id are present.
        let mut cbor = vector_u8::new();
        let _cbor = rt::guard(&raw mut cbor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ConvertJSONToCBOR(
                        SpanFrom(c"{\"id\":42,\"method\":\"Foo.executeBar\",\"sessionId\":42}".as_ptr()),
                        &raw mut cbor,
                    )
                    .ok(),
                ),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        138,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"json::ConvertJSONToCBOR( SpanFrom(\"{\\\"id\\\":42,\\\"method\\\":\\\"Foo.executeBar\\\",\" \"\\\"sessionId\\\":42\" \"}\"), &cbor) .ok()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::large!(dispatchable, Dispatchable);
        Dispatchable::ctor(
            dispatchable,
            SpanFrom_vector_u8_void(&raw const cbor),
            string_view::__Cr_new_41bb1(),
            &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        let _dispatchable = rt::guard(dispatchable);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        140,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::HasCallId(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        141,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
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
            {
                rt::temp!(t_13, DispatchResponse);
                EqHelper::Compare_DispatchCode_DispatchCode(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::Code({
                        Dispatchable::DispatchError(t_13.p(), dispatchable);
                        t_13.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, DispatchResponse);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_f0caa(
                    &raw mut gtest_ar,
                    c"\"Message may have string 'sessionId' property\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    c"Message may have string 'sessionId' property".as_ptr() as *const [i8; 45],
                    DispatchResponse::Message({
                        Dispatchable::DispatchError(t_17.p(), dispatchable);
                        t_17.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static DispatchableTest_MessageMayHaveStringSessionIdProperty_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DispatchableTest_MessageMayHaveStringSessionIdProperty_Test_test_info_() {
    *DispatchableTest_MessageMayHaveStringSessionIdProperty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3fb6);
        string::ctor_0(t_1.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MessageMayHaveStringSessionIdProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                129,
            ),
            unique_ptr_3fb6::release({
                *t_4.p() = make_unique_2dbd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTest_MessageMayHaveStringSessionIdProperty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMayHaveObjectParamsProperty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageMayHaveObjectParamsProperty_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchableTest_MessageMayHaveObjectParamsProperty_Test),
    pub delete: unsafe fn(*mut DispatchableTest_MessageMayHaveObjectParamsProperty_Test),
    pub SetUp: unsafe fn(*mut DispatchableTest_MessageMayHaveObjectParamsProperty_Test),
    pub TearDown: unsafe fn(*mut DispatchableTest_MessageMayHaveObjectParamsProperty_Test),
    pub TestBody: unsafe fn(*mut DispatchableTest_MessageMayHaveObjectParamsProperty_Test),
    pub Setup: unsafe fn(
        *mut DispatchableTest_MessageMayHaveObjectParamsProperty_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchableTest_MessageMayHaveObjectParamsProperty_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchableTest_MessageMayHaveObjectParamsProperty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchableTest_MessageMayHaveObjectParamsProperty_Test_vtable {
        destroy: DispatchableTest_MessageMayHaveObjectParamsProperty_Test::dtor,
        delete: |p0| unsafe {
            DispatchableTest_MessageMayHaveObjectParamsProperty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchableTest_MessageMayHaveObjectParamsProperty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchableTest_MessageMayHaveObjectParamsProperty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DispatchableTest_MessageMayHaveObjectParamsProperty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This time, we fail to use the correct type for the params property.
        let mut cbor = vector_u8::new();
        let _cbor = rt::guard(&raw mut cbor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ConvertJSONToCBOR(
                        SpanFrom(c"{\"id\":42,\"method\":\"Foo.executeBar\",\"params\":42}".as_ptr()),
                        &raw mut cbor,
                    )
                    .ok(),
                ),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        155,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"json::ConvertJSONToCBOR( SpanFrom(\"{\\\"id\\\":42,\\\"method\\\":\\\"Foo.executeBar\\\",\" \"\\\"params\\\":42\" \"}\"), &cbor) .ok()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::large!(dispatchable, Dispatchable);
        Dispatchable::ctor(
            dispatchable,
            SpanFrom_vector_u8_void(&raw const cbor),
            string_view::__Cr_new_41bb1(),
            &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        let _dispatchable = rt::guard(dispatchable);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        157,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::HasCallId(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        158,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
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
            {
                rt::temp!(t_13, DispatchResponse);
                EqHelper::Compare_DispatchCode_DispatchCode(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::Code({
                        Dispatchable::DispatchError(t_13.p(), dispatchable);
                        t_13.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, DispatchResponse);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_1bcac(
                    &raw mut gtest_ar,
                    c"\"Message may have object 'params' property\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    c"Message may have object 'params' property".as_ptr() as *const [i8; 42],
                    DispatchResponse::Message({
                        Dispatchable::DispatchError(t_17.p(), dispatchable);
                        t_17.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static DispatchableTest_MessageMayHaveObjectParamsProperty_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DispatchableTest_MessageMayHaveObjectParamsProperty_Test_test_info_() {
    *DispatchableTest_MessageMayHaveObjectParamsProperty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ec85_dec85);
        string::ctor_0(t_1.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MessageMayHaveObjectParamsProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                147,
            ),
            __Cr_unique_ptr_ec85_dec85::release({
                *t_4.p() = make_unique_bb55();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTest_MessageMayHaveObjectParamsProperty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageWithUnknownProperty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_MessageWithUnknownProperty_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchableTest_MessageWithUnknownProperty_Test),
    pub delete: unsafe fn(*mut DispatchableTest_MessageWithUnknownProperty_Test),
    pub SetUp: unsafe fn(*mut DispatchableTest_MessageWithUnknownProperty_Test),
    pub TearDown: unsafe fn(*mut DispatchableTest_MessageWithUnknownProperty_Test),
    pub TestBody: unsafe fn(*mut DispatchableTest_MessageWithUnknownProperty_Test),
    pub Setup:
        unsafe fn(*mut DispatchableTest_MessageWithUnknownProperty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchableTest_MessageWithUnknownProperty_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchableTest_MessageWithUnknownProperty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchableTest_MessageWithUnknownProperty_Test_vtable {
        destroy: DispatchableTest_MessageWithUnknownProperty_Test::dtor,
        delete: |p0| unsafe {
            DispatchableTest_MessageWithUnknownProperty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchableTest_MessageWithUnknownProperty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchableTest_MessageWithUnknownProperty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DispatchableTest_MessageWithUnknownProperty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This time we set the 'unknown' property, so we are told what's allowed.
        let mut cbor = vector_u8::new();
        let _cbor = rt::guard(&raw mut cbor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ConvertJSONToCBOR(SpanFrom(c"{\"id\":42,\"unknown\":42}".as_ptr()), &raw mut cbor).ok(),
                ),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        169,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"json::ConvertJSONToCBOR(SpanFrom(\"{\\\"id\\\":42,\\\"unknown\\\":42}\"), &cbor) .ok()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::large!(dispatchable, Dispatchable);
        Dispatchable::ctor(
            dispatchable,
            SpanFrom_vector_u8_void(&raw const cbor),
            string_view::__Cr_new_41bb1(),
            &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        let _dispatchable = rt::guard(dispatchable);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        171,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::HasCallId(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        172,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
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
            {
                rt::temp!(t_13, DispatchResponse);
                EqHelper::Compare_DispatchCode_DispatchCode(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::Code({
                        Dispatchable::DispatchError(t_13.p(), dispatchable);
                        t_13.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, DispatchResponse);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_9f480(
                    &raw mut gtest_ar,
                    c"\"Message has property other than 'id', 'method', 'sessionId', 'params'\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    c"Message has property other than 'id', 'method', 'sessionId', 'params'".as_ptr()
                        as *const [i8; 70],
                    DispatchResponse::Message({
                        Dispatchable::DispatchError(t_17.p(), dispatchable);
                        t_17.live()
                    }),
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static DispatchableTest_MessageWithUnknownProperty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DispatchableTest_MessageWithUnknownProperty_Test_test_info_() {
    *DispatchableTest_MessageWithUnknownProperty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b7a);
        string::ctor_0(t_1.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MessageWithUnknownProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                164,
            ),
            unique_ptr_6b7a::release({
                *t_4.p() = make_unique_250a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTest_MessageWithUnknownProperty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_DuplicateMapKey_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_DuplicateMapKey_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchableTest_DuplicateMapKey_Test),
    pub delete: unsafe fn(*mut DispatchableTest_DuplicateMapKey_Test),
    pub SetUp: unsafe fn(*mut DispatchableTest_DuplicateMapKey_Test),
    pub TearDown: unsafe fn(*mut DispatchableTest_DuplicateMapKey_Test),
    pub TestBody: unsafe fn(*mut DispatchableTest_DuplicateMapKey_Test),
    pub Setup: unsafe fn(*mut DispatchableTest_DuplicateMapKey_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchableTest_DuplicateMapKey_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchableTest_DuplicateMapKey_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchableTest_DuplicateMapKey_Test_vtable {
        destroy: DispatchableTest_DuplicateMapKey_Test::dtor,
        delete: |p0| unsafe {
            DispatchableTest_DuplicateMapKey_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchableTest_DuplicateMapKey_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchableTest_DuplicateMapKey_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DispatchableTest_DuplicateMapKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jsons = rt::room!(array_string_4);
        string::ctor_0(
            &raw mut jsons.__elems_ as *mut string,
            c"{\"id\":42,\"id\":42}".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        string::ctor_0(
            (&raw mut jsons.__elems_ as *mut string).add(1),
            c"{\"params\":null,\"params\":null}".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        string::ctor_0(
            (&raw mut jsons.__elems_ as *mut string).add(2),
            c"{\"method\":\"foo\",\"method\":\"foo\"}".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        string::ctor_0(
            (&raw mut jsons.__elems_ as *mut string).add(3),
            c"{\"sessionId\":\"42\",\"sessionId\":\"42\"}".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        let _jsons = rt::guard(&raw mut jsons);
        for json in rt::each(array_string_4::begin(&raw const jsons).__i_, array_string_4::end(&raw const jsons).__i_) {
            let mut gtest_trace_185 = rt::room!(ScopedTrace);
            {
                rt::temp!(t_1, string);
                ScopedTrace::ctor_string_ref(
                    &raw mut gtest_trace_185,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                    185,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"json = ".as_ptr(), json);
                        t_1.live()
                    },
                );
            }
            let _gtest_trace_185 = rt::guard(&raw mut gtest_trace_185);
            let mut cbor = vector_u8::new();
            let _cbor = rt::guard(&raw mut cbor);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        ConvertJSONToCBOR(SpanFrom_string_ref(json), &raw mut cbor).ok(),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_5, string);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_4.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size_: 59,
                            },
                            187,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_5.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"json::ConvertJSONToCBOR(SpanFrom(json), &cbor).ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_5.live()
                            }),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                    return;
                }
            }
            rt::large!(dispatchable, Dispatchable);
            Dispatchable::ctor(
                dispatchable,
                SpanFrom_vector_u8_void(&raw const cbor),
                string_view::__Cr_new_41bb1(),
                &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
            );
            let _dispatchable = rt::guard(dispatchable);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size_: 59,
                            },
                            189,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_9.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dispatchable.ok()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_9.live()
                            }),
                        );
                        AssertHelper::op_assign(t_8.live(), a_7);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_10, DispatchResponse);
                    EqHelper::Compare_DispatchCode_DispatchCode(
                        &raw mut gtest_ar,
                        c"DispatchCode::PARSE_ERROR".as_ptr(),
                        c"dispatchable.DispatchError().Code()".as_ptr(),
                        &dispatch_code::PARSE_ERROR,
                        &DispatchResponse::Code({
                            Dispatchable::DispatchError(t_10.p(), dispatchable);
                            t_10.live()
                        }),
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            190,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_15, PolymorphicMatcher_StartsWithMatcher_string);
                    rt::temp!(t_14, PredicateFormatterFromMatcher_e2cd);
                    rt::temp!(t_16, DispatchResponse);
                    MakePredicateFormatterFromMatcher_eeb3(t_14.p(), {
                        StartsWith_i8_array(
                            t_15.p(),
                            c"CBOR: duplicate map key at position ".as_ptr() as *const [i8; 37],
                        );
                        t_15.live()
                    });
                    PredicateFormatterFromMatcher_e2cd::call_string(
                        &raw mut gtest_ar,
                        t_14.live(),
                        c"dispatchable.DispatchError().Message()".as_ptr(),
                        DispatchResponse::Message({
                            Dispatchable::DispatchError(t_16.p(), dispatchable);
                            t_16.live()
                        }),
                    );
                }
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor(
                            t_19.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            192,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
        }
    }
}

pub static DispatchableTest_DuplicateMapKey_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DispatchableTest_DuplicateMapKey_Test_test_info_() {
    *DispatchableTest_DuplicateMapKey_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c526);
        string::ctor_0(t_1.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DuplicateMapKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    179,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                179,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                179,
            ),
            unique_ptr_c526::release({
                *t_4.p() = make_unique_4cb8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTest_DuplicateMapKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_ValidMessageParsesOK_NoParams_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_ValidMessageParsesOK_NoParams_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchableTest_ValidMessageParsesOK_NoParams_Test),
    pub delete: unsafe fn(*mut DispatchableTest_ValidMessageParsesOK_NoParams_Test),
    pub SetUp: unsafe fn(*mut DispatchableTest_ValidMessageParsesOK_NoParams_Test),
    pub TearDown: unsafe fn(*mut DispatchableTest_ValidMessageParsesOK_NoParams_Test),
    pub TestBody: unsafe fn(*mut DispatchableTest_ValidMessageParsesOK_NoParams_Test),
    pub Setup:
        unsafe fn(*mut DispatchableTest_ValidMessageParsesOK_NoParams_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchableTest_ValidMessageParsesOK_NoParams_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchableTest_ValidMessageParsesOK_NoParams_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchableTest_ValidMessageParsesOK_NoParams_Test_vtable {
        destroy: DispatchableTest_ValidMessageParsesOK_NoParams_Test::dtor,
        delete: |p0| unsafe {
            DispatchableTest_ValidMessageParsesOK_NoParams_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchableTest_ValidMessageParsesOK_NoParams_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchableTest_ValidMessageParsesOK_NoParams_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DispatchableTest_ValidMessageParsesOK_NoParams_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jsons = rt::room!(array_string_2);
        string::ctor_0(
            &raw mut jsons.__elems_ as *mut string,
            c"{\"id\":42,\"method\":\"Foo.executeBar\",\"sessionId\":\"f421ssvaz4\"}".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        string::ctor_0(
            (&raw mut jsons.__elems_ as *mut string).add(1),
            c"{\"id\":42,\"method\":\"Foo.executeBar\",\"sessionId\":\"f421ssvaz4\",\"params\":null}".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        let _jsons = rt::guard(&raw mut jsons);
        for json in rt::each(array_string_2::begin(&raw const jsons).__i_, array_string_2::end(&raw const jsons).__i_) {
            let mut gtest_trace_203 = rt::room!(ScopedTrace);
            {
                rt::temp!(t_1, string);
                ScopedTrace::ctor_string_ref(
                    &raw mut gtest_trace_203,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                    203,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"json = ".as_ptr(), json);
                        t_1.live()
                    },
                );
            }
            let _gtest_trace_203 = rt::guard(&raw mut gtest_trace_203);
            let mut cbor = vector_u8::new();
            let _cbor = rt::guard(&raw mut cbor);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        ConvertJSONToCBOR(SpanFrom_string_ref(json), &raw mut cbor).ok(),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_5, string);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_4.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size_: 59,
                            },
                            205,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_5.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"json::ConvertJSONToCBOR(SpanFrom(json), &cbor).ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_5.live()
                            }),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                    return;
                }
            }
            rt::large!(dispatchable, Dispatchable);
            Dispatchable::ctor(
                dispatchable,
                SpanFrom_vector_u8_void(&raw const cbor),
                string_view::__Cr_new_41bb1(),
                &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
            );
            let _dispatchable = rt::guard(dispatchable);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size_: 59,
                            },
                            207,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_9.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dispatchable.ok()".as_ptr(),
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
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Dispatchable::HasCallId(dispatchable)),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size_: 59,
                            },
                            208,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_13.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dispatchable.HasCallId()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"42".as_ptr(),
                    c"dispatchable.CallId()".as_ptr(),
                    &42,
                    &Dispatchable::CallId(dispatchable),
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
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            209,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_17, string);
                    EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_37024(
                        &raw mut gtest_ar,
                        c"\"Foo.executeBar\"".as_ptr(),
                        c"std::string(dispatchable.Method().begin(), dispatchable.Method().end())".as_ptr(),
                        c"Foo.executeBar".as_ptr() as *const [i8; 15],
                        {
                            string::ctor___wrap_iter_const_u8_ptr_0(
                                t_17.p(),
                                Dispatchable::Method(dispatchable).begin(),
                                Dispatchable::Method(dispatchable).end(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_17.live()
                        },
                    );
                }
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
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            211,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_21, string);
                    EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_78cbf(
                        &raw mut gtest_ar,
                        c"\"f421ssvaz4\"".as_ptr(),
                        c"std::string(dispatchable.SessionId().begin(), dispatchable.SessionId().end())".as_ptr(),
                        c"f421ssvaz4".as_ptr() as *const [i8; 11],
                        {
                            string::ctor___wrap_iter_const_u8_ptr_0(
                                t_21.p(),
                                Dispatchable::SessionId(dispatchable).begin(),
                                Dispatchable::SessionId(dispatchable).end(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_21.live()
                        },
                    );
                }
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            213,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Dispatchable::Params(dispatchable).empty()),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_28, string);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size_: 59,
                            },
                            214,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dispatchable.Params().empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_28.live()
                            }),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
    }
}

pub static DispatchableTest_ValidMessageParsesOK_NoParams_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DispatchableTest_ValidMessageParsesOK_NoParams_Test_test_info_() {
    *DispatchableTest_ValidMessageParsesOK_NoParams_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e35e);
        string::ctor_0(t_1.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ValidMessageParsesOK_NoParams".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    196,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                196,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                196,
            ),
            unique_ptr_e35e::release({
                *t_4.p() = make_unique_656b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTest_ValidMessageParsesOK_NoParams_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_ValidMessageParsesOK_WithParams_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_ValidMessageParsesOK_WithParams_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchableTest_ValidMessageParsesOK_WithParams_Test),
    pub delete: unsafe fn(*mut DispatchableTest_ValidMessageParsesOK_WithParams_Test),
    pub SetUp: unsafe fn(*mut DispatchableTest_ValidMessageParsesOK_WithParams_Test),
    pub TearDown: unsafe fn(*mut DispatchableTest_ValidMessageParsesOK_WithParams_Test),
    pub TestBody: unsafe fn(*mut DispatchableTest_ValidMessageParsesOK_WithParams_Test),
    pub Setup: unsafe fn(
        *mut DispatchableTest_ValidMessageParsesOK_WithParams_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchableTest_ValidMessageParsesOK_WithParams_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchableTest_ValidMessageParsesOK_WithParams_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchableTest_ValidMessageParsesOK_WithParams_Test_vtable {
        destroy: DispatchableTest_ValidMessageParsesOK_WithParams_Test::dtor,
        delete: |p0| unsafe {
            DispatchableTest_ValidMessageParsesOK_WithParams_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchableTest_ValidMessageParsesOK_WithParams_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchableTest_ValidMessageParsesOK_WithParams_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DispatchableTest_ValidMessageParsesOK_WithParams_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut cbor = vector_u8::new();
        let _cbor = rt::guard(&raw mut cbor);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut cbor);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut cbor, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"id".as_ptr()), &raw mut cbor);
        EncodeInt32(42, &raw mut cbor);
        EncodeString8(SpanFrom(c"method".as_ptr()), &raw mut cbor);
        EncodeString8(SpanFrom(c"Foo.executeBar".as_ptr()), &raw mut cbor);
        EncodeString8(SpanFrom(c"params".as_ptr()), &raw mut cbor);
        let mut params_envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut params_envelope, &raw mut cbor);
        // The |Dispatchable| class does not parse into the "params" envelope,
        // so we can stick anything into there for the purpose of this test.
        // For convenience, we use a String8.
        EncodeString8(SpanFrom(c"params payload".as_ptr()), &raw mut cbor);
        EnvelopeEncoder::EncodeStop(&raw mut params_envelope, &raw mut cbor);
        EncodeString8(SpanFrom(c"sessionId".as_ptr()), &raw mut cbor);
        EncodeString8(SpanFrom(c"f421ssvaz4".as_ptr()), &raw mut cbor);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut cbor, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut cbor);
        rt::large!(dispatchable, Dispatchable);
        Dispatchable::ctor(
            dispatchable,
            SpanFrom_vector_u8_void(&raw const cbor),
            string_view { __data_: c"associated data".as_ptr(), __size_: 15 },
            &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        let _dispatchable = rt::guard(dispatchable);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        240,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Dispatchable::HasCallId(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        241,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"dispatchable.CallId()".as_ptr(),
                &42,
                &Dispatchable::CallId(dispatchable),
            );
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_12, string);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_37024(
                    &raw mut gtest_ar,
                    c"\"Foo.executeBar\"".as_ptr(),
                    c"std::string(dispatchable.Method().begin(), dispatchable.Method().end())".as_ptr(),
                    c"Foo.executeBar".as_ptr() as *const [i8; 15],
                    {
                        string::ctor___wrap_iter_const_u8_ptr_0(
                            t_12.p(),
                            Dispatchable::Method(dispatchable).begin(),
                            Dispatchable::Method(dispatchable).end(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_12.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, string);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_78cbf(
                    &raw mut gtest_ar,
                    c"\"f421ssvaz4\"".as_ptr(),
                    c"std::string(dispatchable.SessionId().begin(), dispatchable.SessionId().end())".as_ptr(),
                    c"f421ssvaz4".as_ptr() as *const [i8; 11],
                    {
                        string::ctor___wrap_iter_const_u8_ptr_0(
                            t_16.p(),
                            Dispatchable::SessionId(dispatchable).begin(),
                            Dispatchable::SessionId(dispatchable).end(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_16.live()
                    },
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        let mut params_tokenizer = rt::room!(CBORTokenizer);
        CBORTokenizer::ctor(&raw mut params_tokenizer, Dispatchable::Params(dispatchable));
        let _params_tokenizer = rt::guard(&raw mut params_tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"cbor::CBORTokenTag::ENVELOPE".as_ptr(),
                c"params_tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::ENVELOPE,
                &CBORTokenizer::TokenTag(&raw const params_tokenizer),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
                return;
            }
        }
        CBORTokenizer::EnterEnvelope(&raw mut params_tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_CBORTokenTag_CBORTokenTag(
                &raw mut gtest_ar,
                c"cbor::CBORTokenTag::STRING8".as_ptr(),
                c"params_tokenizer.TokenTag()".as_ptr(),
                &cbor_token_tag::STRING8,
                &CBORTokenizer::TokenTag(&raw const params_tokenizer),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        250,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_26, string);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_37024(
                    &raw mut gtest_ar,
                    c"\"params payload\"".as_ptr(),
                    c"std::string(params_tokenizer.GetString8().begin(), params_tokenizer.GetString8().end())".as_ptr(),
                    c"params payload".as_ptr() as *const [i8; 15],
                    {
                        string::ctor___wrap_iter_const_u8_ptr_0(
                            t_26.p(),
                            CBORTokenizer::GetString8(&raw const params_tokenizer).begin(),
                            CBORTokenizer::GetString8(&raw const params_tokenizer).end(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_26.live()
                    },
                );
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_view_i8_array(
                &raw mut gtest_ar,
                c"dispatchable.AssociatedData()".as_ptr(),
                c"\"associated data\"".as_ptr(),
                &Dispatchable::AssociatedData(dispatchable),
                c"associated data".as_ptr() as *const [i8; 16],
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
    }
}

pub static DispatchableTest_ValidMessageParsesOK_WithParams_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DispatchableTest_ValidMessageParsesOK_WithParams_Test_test_info_() {
    *DispatchableTest_ValidMessageParsesOK_WithParams_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7cb1);
        string::ctor_0(t_1.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ValidMessageParsesOK_WithParams".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    218,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                218,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                218,
            ),
            unique_ptr_7cb1::release({
                *t_4.p() = make_unique_3000();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTest_ValidMessageParsesOK_WithParams_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_FaultyCBORTrailingJunk_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTest_FaultyCBORTrailingJunk_Test_vtable {
    pub destroy: unsafe fn(*mut DispatchableTest_FaultyCBORTrailingJunk_Test),
    pub delete: unsafe fn(*mut DispatchableTest_FaultyCBORTrailingJunk_Test),
    pub SetUp: unsafe fn(*mut DispatchableTest_FaultyCBORTrailingJunk_Test),
    pub TearDown: unsafe fn(*mut DispatchableTest_FaultyCBORTrailingJunk_Test),
    pub TestBody: unsafe fn(*mut DispatchableTest_FaultyCBORTrailingJunk_Test),
    pub Setup: unsafe fn(*mut DispatchableTest_FaultyCBORTrailingJunk_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DispatchableTest_FaultyCBORTrailingJunk_Test_VTABLE: rt::Const<(
    rt::VTable<DispatchableTest_FaultyCBORTrailingJunk_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DispatchableTest_FaultyCBORTrailingJunk_Test_vtable {
        destroy: DispatchableTest_FaultyCBORTrailingJunk_Test::dtor,
        delete: |p0| unsafe {
            DispatchableTest_FaultyCBORTrailingJunk_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DispatchableTest_FaultyCBORTrailingJunk_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DispatchableTest_FaultyCBORTrailingJunk_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DispatchableTest_FaultyCBORTrailingJunk_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // In addition to the higher level parsing errors, we also catch CBOR
        // structural corruption. E.g., in this case, the message would be
        // OK but has some extra trailing bytes.
        let mut cbor = vector_u8::new();
        let _cbor = rt::guard(&raw mut cbor);
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut envelope, &raw mut cbor);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut cbor, &mut EncodeIndefiniteLengthMapStart());
        EncodeString8(SpanFrom(c"id".as_ptr()), &raw mut cbor);
        EncodeInt32(42, &raw mut cbor);
        EncodeString8(SpanFrom(c"method".as_ptr()), &raw mut cbor);
        EncodeString8(SpanFrom(c"Foo.executeBar".as_ptr()), &raw mut cbor);
        EncodeString8(SpanFrom(c"sessionId".as_ptr()), &raw mut cbor);
        EncodeString8(SpanFrom(c"f421ssvaz4".as_ptr()), &raw mut cbor);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut cbor, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut envelope, &raw mut cbor);
        let trailing_junk_pos = vector_u8::size(&raw const cbor);
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut cbor, &mut b't');
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut cbor, &mut b'r');
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut cbor, &mut b'a');
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut cbor, &mut b'i');
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut cbor, &mut b'l');
        rt::large!(dispatchable, Dispatchable);
        Dispatchable::ctor(
            dispatchable,
            SpanFrom_vector_u8_void(&raw const cbor),
            string_view::__Cr_new_41bb1(),
            &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        let _dispatchable = rt::guard(dispatchable);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        279,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, DispatchResponse);
                EqHelper::Compare_DispatchCode_DispatchCode(
                    &raw mut gtest_ar,
                    c"DispatchCode::PARSE_ERROR".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::PARSE_ERROR,
                    &DispatchResponse::Code({
                        Dispatchable::DispatchError(t_5.p(), dispatchable);
                        t_5.live()
                    }),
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        280,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"57u".as_ptr(),
                c"trailing_junk_pos".as_ptr(),
                &57,
                &raw const trailing_junk_pos,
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_12, DispatchResponse);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_0e933(
                    &raw mut gtest_ar,
                    c"\"CBOR: trailing junk at position 57\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    c"CBOR: trailing junk at position 57".as_ptr() as *const [i8; 35],
                    DispatchResponse::Message({
                        Dispatchable::DispatchError(t_12.p(), dispatchable);
                        t_12.live()
                    }),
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static DispatchableTest_FaultyCBORTrailingJunk_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DispatchableTest_FaultyCBORTrailingJunk_Test_test_info_() {
    *DispatchableTest_FaultyCBORTrailingJunk_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_25a5_525a5);
        string::ctor_0(t_1.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FaultyCBORTrailingJunk".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                256,
            ),
            __Cr_unique_ptr_25a5_525a5::release({
                *t_4.p() = make_unique_26f3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTest_FaultyCBORTrailingJunk_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateErrorResponseTest_SmokeTest_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateErrorResponseTest_SmokeTest_Test_vtable {
    pub destroy: unsafe fn(*mut CreateErrorResponseTest_SmokeTest_Test),
    pub delete: unsafe fn(*mut CreateErrorResponseTest_SmokeTest_Test),
    pub SetUp: unsafe fn(*mut CreateErrorResponseTest_SmokeTest_Test),
    pub TearDown: unsafe fn(*mut CreateErrorResponseTest_SmokeTest_Test),
    pub TestBody: unsafe fn(*mut CreateErrorResponseTest_SmokeTest_Test),
    pub Setup: unsafe fn(*mut CreateErrorResponseTest_SmokeTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CreateErrorResponseTest_SmokeTest_Test_VTABLE: rt::Const<(
    rt::VTable<CreateErrorResponseTest_SmokeTest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CreateErrorResponseTest_SmokeTest_Test_vtable {
        destroy: CreateErrorResponseTest_SmokeTest_Test::dtor,
        delete: |p0| unsafe {
            CreateErrorResponseTest_SmokeTest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CreateErrorResponseTest_SmokeTest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CreateErrorResponseTest_SmokeTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const CreateErrorResponseTest_SmokeTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut serializable: unique_ptr_Serializable = {
            rt::temp!(t_2, string);
            rt::temp!(t_1, DispatchResponse);
            DispatchResponse::InvalidParams(t_1.p(), {
                string::ctor_0(t_2.p(), c"invalid params message".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            });
            CreateErrorResponse(42, t_1.live())
        };
        let _serializable = rt::guard(&raw mut serializable);
        let mut json = rt::room!(string);
        string::ctor(&raw mut json);
        let _json = rt::guard(&raw mut json);
        let status: Status = {
            rt::temp!(t_3, vector_u8);
            Serializable::Serialize(t_3.p(), serializable.op_arrow());
            ConvertCBORToJSON(SpanFrom_vector_u8_void(t_3.live()), &raw mut json)
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(status.ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        295,
                        string::to_string_view({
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
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_75cb5(&raw mut gtest_ar, c"\"{\\\"id\\\":42,\\\"error\\\":\" \"{\\\"code\\\":-32602,\" \"\\\"message\\\":\\\"invalid params message\\\"}}\"".as_ptr(), c"json".as_ptr(), c"{\"id\":42,\"error\":{\"code\":-32602,\"message\":\"invalid params message\"}}".as_ptr() as *const [i8; 69], &raw const json);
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        300,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static CreateErrorResponseTest_SmokeTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CreateErrorResponseTest_SmokeTest_Test_test_info_() {
    *CreateErrorResponseTest_SmokeTest_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4a78);
        string::ctor_0(t_1.p(), c"CreateErrorResponseTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmokeTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    289,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                289,
            ),
            unique_ptr_4a78::release({
                *t_4.p() = make_unique_7e18();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CreateErrorResponseTest_SmokeTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateErrorNotificationTest_SmokeTest_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateErrorNotificationTest_SmokeTest_Test_vtable {
    pub destroy: unsafe fn(*mut CreateErrorNotificationTest_SmokeTest_Test),
    pub delete: unsafe fn(*mut CreateErrorNotificationTest_SmokeTest_Test),
    pub SetUp: unsafe fn(*mut CreateErrorNotificationTest_SmokeTest_Test),
    pub TearDown: unsafe fn(*mut CreateErrorNotificationTest_SmokeTest_Test),
    pub TestBody: unsafe fn(*mut CreateErrorNotificationTest_SmokeTest_Test),
    pub Setup: unsafe fn(*mut CreateErrorNotificationTest_SmokeTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CreateErrorNotificationTest_SmokeTest_Test_VTABLE: rt::Const<(
    rt::VTable<CreateErrorNotificationTest_SmokeTest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CreateErrorNotificationTest_SmokeTest_Test_vtable {
        destroy: CreateErrorNotificationTest_SmokeTest_Test::dtor,
        delete: |p0| unsafe {
            CreateErrorNotificationTest_SmokeTest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CreateErrorNotificationTest_SmokeTest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CreateErrorNotificationTest_SmokeTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const CreateErrorNotificationTest_SmokeTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut serializable: unique_ptr_Serializable = {
            rt::temp!(t_2, string);
            rt::temp!(t_1, DispatchResponse);
            DispatchResponse::InvalidRequest(t_1.p(), {
                string::ctor_0(t_2.p(), c"oops!".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            });
            CreateErrorNotification(t_1.live())
        };
        let _serializable = rt::guard(&raw mut serializable);
        let mut json = rt::room!(string);
        string::ctor(&raw mut json);
        let _json = rt::guard(&raw mut json);
        let status: Status = {
            rt::temp!(t_3, vector_u8);
            Serializable::Serialize(t_3.p(), serializable.op_arrow());
            ConvertCBORToJSON(SpanFrom_vector_u8_void(t_3.live()), &raw mut json)
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(status.ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        309,
                        string::to_string_view({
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
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_62f36(
                &raw mut gtest_ar,
                c"\"{\\\"error\\\":{\\\"code\\\":-32600,\\\"message\\\":\\\"oops!\\\"}}\"".as_ptr(),
                c"json".as_ptr(),
                c"{\"error\":{\"code\":-32600,\"message\":\"oops!\"}}".as_ptr() as *const [i8; 44],
                &raw const json,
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        310,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static CreateErrorNotificationTest_SmokeTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CreateErrorNotificationTest_SmokeTest_Test_test_info_() {
    *CreateErrorNotificationTest_SmokeTest_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9699);
        string::ctor_0(t_1.p(), c"CreateErrorNotificationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmokeTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                303,
            ),
            unique_ptr_9699::release({
                *t_4.p() = make_unique_febf();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CreateErrorNotificationTest_SmokeTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateResponseTest_SmokeTest_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateResponseTest_SmokeTest_Test_vtable {
    pub destroy: unsafe fn(*mut CreateResponseTest_SmokeTest_Test),
    pub delete: unsafe fn(*mut CreateResponseTest_SmokeTest_Test),
    pub SetUp: unsafe fn(*mut CreateResponseTest_SmokeTest_Test),
    pub TearDown: unsafe fn(*mut CreateResponseTest_SmokeTest_Test),
    pub TestBody: unsafe fn(*mut CreateResponseTest_SmokeTest_Test),
    pub Setup: unsafe fn(*mut CreateResponseTest_SmokeTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CreateResponseTest_SmokeTest_Test_VTABLE: rt::Const<
    (rt::VTable<CreateResponseTest_SmokeTest_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CreateResponseTest_SmokeTest_Test_vtable {
        destroy: CreateResponseTest_SmokeTest_Test::dtor,
        delete: |p0| unsafe {
            CreateResponseTest_SmokeTest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CreateResponseTest_SmokeTest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CreateResponseTest_SmokeTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const CreateResponseTest_SmokeTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut serializable = CreateResponse(
            42,
            unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        let _serializable = rt::guard(&raw mut serializable);
        let mut json = rt::room!(string);
        string::ctor(&raw mut json);
        let _json = rt::guard(&raw mut json);
        let status: Status = {
            rt::temp!(t_1, vector_u8);
            Serializable::Serialize(t_1.p(), serializable.op_arrow());
            ConvertCBORToJSON(SpanFrom_vector_u8_void(t_1.live()), &raw mut json)
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(status.ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        318,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"status.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_47949(
                &raw mut gtest_ar,
                c"\"{\\\"id\\\":42,\\\"result\\\":{}}\"".as_ptr(),
                c"json".as_ptr(),
                c"{\"id\":42,\"result\":{}}".as_ptr() as *const [i8; 22],
                &raw const json,
            );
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static CreateResponseTest_SmokeTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CreateResponseTest_SmokeTest_Test_test_info_() {
    *CreateResponseTest_SmokeTest_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9551);
        string::ctor_0(t_1.p(), c"CreateResponseTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmokeTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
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
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                313,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                313,
            ),
            unique_ptr_9551::release({
                *t_4.p() = make_unique_9460();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CreateResponseTest_SmokeTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateNotificationTest_SmokeTest_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateNotificationTest_SmokeTest_Test_vtable {
    pub destroy: unsafe fn(*mut CreateNotificationTest_SmokeTest_Test),
    pub delete: unsafe fn(*mut CreateNotificationTest_SmokeTest_Test),
    pub SetUp: unsafe fn(*mut CreateNotificationTest_SmokeTest_Test),
    pub TearDown: unsafe fn(*mut CreateNotificationTest_SmokeTest_Test),
    pub TestBody: unsafe fn(*mut CreateNotificationTest_SmokeTest_Test),
    pub Setup: unsafe fn(*mut CreateNotificationTest_SmokeTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CreateNotificationTest_SmokeTest_Test_VTABLE: rt::Const<(
    rt::VTable<CreateNotificationTest_SmokeTest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CreateNotificationTest_SmokeTest_Test_vtable {
        destroy: CreateNotificationTest_SmokeTest_Test::dtor,
        delete: |p0| unsafe {
            CreateNotificationTest_SmokeTest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CreateNotificationTest_SmokeTest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CreateNotificationTest_SmokeTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const CreateNotificationTest_SmokeTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut serializable = CreateNotification(
            c"Foo.bar".as_ptr(),
            unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        let _serializable = rt::guard(&raw mut serializable);
        let mut json = rt::room!(string);
        string::ctor(&raw mut json);
        let _json = rt::guard(&raw mut json);
        let status: Status = {
            rt::temp!(t_1, vector_u8);
            Serializable::Serialize(t_1.p(), serializable.op_arrow());
            ConvertCBORToJSON(SpanFrom_vector_u8_void(t_1.live()), &raw mut json)
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(status.ok()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        327,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"status.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_92b43(
                &raw mut gtest_ar,
                c"\"{\\\"method\\\":\\\"Foo.bar\\\",\\\"params\\\":{}}\"".as_ptr(),
                c"json".as_ptr(),
                c"{\"method\":\"Foo.bar\",\"params\":{}}".as_ptr() as *const [i8; 33],
                &raw const json,
            );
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        328,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static CreateNotificationTest_SmokeTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CreateNotificationTest_SmokeTest_Test_test_info_() {
    *CreateNotificationTest_SmokeTest_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1227_f1227);
        string::ctor_0(t_1.p(), c"CreateNotificationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmokeTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    322,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                322,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                322,
            ),
            __Cr_unique_ptr_1227_f1227::release({
                *t_4.p() = make_unique_6731();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CreateNotificationTest_SmokeTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

// =============================================================================
// UberDispatcher - dispatches between domains (backends).
// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestChannel {
    pub base: FrontendChannel,
    pub cbor_: vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestChannel_vtable {
    pub destroy: unsafe fn(*mut TestChannel),
    pub delete: unsafe fn(*mut TestChannel),
    pub SendProtocolResponse: unsafe fn(*mut TestChannel, i32, usize),
    pub SendProtocolNotification: unsafe fn(*mut TestChannel, usize),
    pub FlushProtocolNotifications: unsafe fn(*mut TestChannel),
}

impl rt::Destroy for TestChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestChannel) { TestChannel::dtor(this) }
}

pub static TestChannel_VTABLE: rt::Const<(rt::VTable<TestChannel_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestChannel_vtable {
        destroy: TestChannel::dtor,
        delete: |p0| unsafe {
            TestChannel::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SendProtocolResponse: |p0, p1, p2| unsafe { TestChannel::SendProtocolResponse(p0, p1, rt::same_bytes(p2)) },
        SendProtocolNotification: |p0, p1| unsafe { TestChannel::SendProtocolNotification(p0, rt::same_bytes(p1)) },
        FlushProtocolNotifications: TestChannel::FlushProtocolNotifications,
    },
},));

impl TestChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: FrontendChannel::new(), cbor_: vector_u8::new() };
        this.base.vptr = &raw const TestChannel_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TestChannel_VTABLE.0.0.slots as *const rt::Table;
        vector_u8::dtor(&raw mut (*this).cbor_);
        FrontendChannel::dtor(this as *mut FrontendChannel);
    }

    #[inline]
    pub unsafe fn JSON(ret: *mut string, this: *const Self) {
        string::ctor(ret);
        let _json = rt::guard(ret);
        ConvertCBORToJSON(SpanFrom_vector_u8_void(&raw const (*this).cbor_), ret);
        _json.forget();
    }

    #[inline]
    pub unsafe fn SendProtocolResponse(this: *mut Self, call_id: i32, mut message: unique_ptr_Serializable) {
        let _message = rt::guard(&raw mut message);
        {
            rt::temp!(t_1, vector_u8);
            Serializable::Serialize(t_1.p(), message.op_arrow());
            vector_u8::__Cr_op_assign_vector_u8_ref_1d503(&raw mut (*this).cbor_, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn SendProtocolNotification(this: *mut Self, mut message: unique_ptr_Serializable) {
        let _message = rt::guard(&raw mut message);
        {
            rt::temp!(t_1, vector_u8);
            Serializable::Serialize(t_1.p(), message.op_arrow());
            vector_u8::__Cr_op_assign_vector_u8_ref_1d503(&raw mut (*this).cbor_, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn FlushProtocolNotifications(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcherTest_MethodNotFound_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcherTest_MethodNotFound_Test_vtable {
    pub destroy: unsafe fn(*mut UberDispatcherTest_MethodNotFound_Test),
    pub delete: unsafe fn(*mut UberDispatcherTest_MethodNotFound_Test),
    pub SetUp: unsafe fn(*mut UberDispatcherTest_MethodNotFound_Test),
    pub TearDown: unsafe fn(*mut UberDispatcherTest_MethodNotFound_Test),
    pub TestBody: unsafe fn(*mut UberDispatcherTest_MethodNotFound_Test),
    pub Setup: unsafe fn(*mut UberDispatcherTest_MethodNotFound_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UberDispatcherTest_MethodNotFound_Test_VTABLE: rt::Const<(
    rt::VTable<UberDispatcherTest_MethodNotFound_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UberDispatcherTest_MethodNotFound_Test_vtable {
        destroy: UberDispatcherTest_MethodNotFound_Test::dtor,
        delete: |p0| unsafe {
            UberDispatcherTest_MethodNotFound_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UberDispatcherTest_MethodNotFound_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UberDispatcherTest_MethodNotFound_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // No domain dispatchers are registered, so unsuprisingly, we'll get a method
        // not found error and can see that DispatchResult::MethodFound() yields
        // false.
        let mut channel = TestChannel::new();
        let _channel = rt::guard(&raw mut channel);
        let mut dispatcher = rt::room!(UberDispatcher);
        UberDispatcher::ctor(&raw mut dispatcher, &raw mut channel as *mut FrontendChannel);
        let _dispatcher = rt::guard(&raw mut dispatcher);
        let mut message = vector_u8::new();
        let _message = rt::guard(&raw mut message);
        ConvertJSONToCBOR(SpanFrom(c"{\"id\":42,\"method\":\"Foo.bar\"}".as_ptr()), &raw mut message);
        rt::large!(dispatchable, Dispatchable);
        Dispatchable::ctor(
            dispatchable,
            SpanFrom_vector_u8_void(&raw const message),
            string_view::__Cr_new_41bb1(),
            &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        let _dispatchable = rt::guard(dispatchable);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size_: 59,
                        },
                        368,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        UberDispatcher::Dispatch(&raw mut dispatcher, dispatchable);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, string);
                EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_75cb5(&raw mut gtest_ar, c"\"{\\\"id\\\":42,\\\"error\\\":\" \"{\\\"code\\\":-32601,\\\"message\\\":\\\"'Foo.bar' wasn't found\\\"}}\"".as_ptr(), c"channel.JSON()".as_ptr(), c"{\"id\":42,\"error\":{\"code\":-32601,\"message\":\"'Foo.bar' wasn't found\"}}".as_ptr() as *const [i8; 69], {
                    TestChannel::JSON(t_5.p(), &raw const channel);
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
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        373,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UberDispatcherTest_MethodNotFound_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UberDispatcherTest_MethodNotFound_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UberDispatcherTest_MethodNotFound_Test_test_info_() {
    *UberDispatcherTest_MethodNotFound_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_febd);
        string::ctor_0(t_1.p(), c"UberDispatcherTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MethodNotFound".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    358,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                358,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                358,
            ),
            unique_ptr_febd::release({
                *t_4.p() = make_unique_bb4e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UberDispatcherTest_MethodNotFound_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

// A domain dispatcher which captured dispatched and executed commands in fields
// for testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestDomain {
    pub base: DomainDispatcher,
    pub dispatched_commands_: vector_string,
    pub executed_commands_: vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestDomain_vtable {
    pub destroy: unsafe fn(*mut TestDomain),
    pub delete: unsafe fn(*mut TestDomain),
    pub Dispatch: unsafe fn(*mut TestDomain, span_const_u8, *mut Dispatchable) -> bool,
}

pub static TestDomain_VTABLE: rt::Const<(rt::VTable<TestDomain_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestDomain_vtable {
        destroy: TestDomain::dtor,
        delete: |p0| unsafe {
            TestDomain::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Dispatch: TestDomain::Dispatch,
    },
},));

impl TestDomain {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TestDomain_VTABLE.0.0.slots as *const rt::Table;
        vector_i32::dtor(&raw mut (*this).executed_commands_);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).dispatched_commands_);
        DomainDispatcher::dtor(this as *mut DomainDispatcher);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, channel: *mut FrontendChannel) {
        DomainDispatcher::ctor(this as *mut DomainDispatcher, channel);
        (*this).base.vptr = &raw const TestDomain_VTABLE.0.0.slots as *const rt::Table;
        (*this).dispatched_commands_ = vector_string::__Cr_new_5aa64();
        (*this).executed_commands_ = vector_i32::new();
    }

    #[inline]
    pub unsafe fn Dispatch(this: *mut Self, command_name: span_const_u8, dispatchable: *mut Dispatchable) -> bool {
        {
            rt::temp!(t_1, string);
            string::ctor___wrap_iter_const_u8_ptr_0(
                t_1.p(),
                command_name.begin(),
                command_name.end(),
                rt::zeroed!(allocator_i8),
            );
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*this).dispatched_commands_, t_1.live());
        }
        vector_i32::__Cr_push_back_i32_ref_f0add(
            &raw mut (*this).executed_commands_,
            &mut Dispatchable::CallId(dispatchable),
        );
        true
    }

    // Command names of the dispatched commands.
    #[inline]
    pub unsafe fn DispatchedCommands(ret: *mut vector_string, this: *const Self) {
        vector_string::__Cr_ctor_vector_string_ref_80f08(ret, &raw const (*this).dispatched_commands_);
    }

    // Call ids of the executed commands.
    #[inline]
    pub unsafe fn ExecutedCommands(ret: *mut vector_i32, this: *const Self) {
        vector_i32::ctor_vector_i32_ref(ret, &raw const (*this).executed_commands_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcherTest_DispatchingToDomainWithRedirects_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcherTest_DispatchingToDomainWithRedirects_Test_vtable {
    pub destroy: unsafe fn(*mut UberDispatcherTest_DispatchingToDomainWithRedirects_Test),
    pub delete: unsafe fn(*mut UberDispatcherTest_DispatchingToDomainWithRedirects_Test),
    pub SetUp: unsafe fn(*mut UberDispatcherTest_DispatchingToDomainWithRedirects_Test),
    pub TearDown: unsafe fn(*mut UberDispatcherTest_DispatchingToDomainWithRedirects_Test),
    pub TestBody: unsafe fn(*mut UberDispatcherTest_DispatchingToDomainWithRedirects_Test),
    pub Setup: unsafe fn(
        *mut UberDispatcherTest_DispatchingToDomainWithRedirects_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UberDispatcherTest_DispatchingToDomainWithRedirects_Test_VTABLE: rt::Const<(
    rt::VTable<UberDispatcherTest_DispatchingToDomainWithRedirects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UberDispatcherTest_DispatchingToDomainWithRedirects_Test_vtable {
        destroy: UberDispatcherTest_DispatchingToDomainWithRedirects_Test::dtor,
        delete: |p0| unsafe {
            UberDispatcherTest_DispatchingToDomainWithRedirects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UberDispatcherTest_DispatchingToDomainWithRedirects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UberDispatcherTest_DispatchingToDomainWithRedirects_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // This time, we register two domain dispatchers (Foo and Bar) and issue one
        // command 'Foo.execute' which executes on Foo and one command 'Foo.redirect'
        // which executes as 'Bar.redirected'.
        let mut channel = TestChannel::new();
        let _channel = rt::guard(&raw mut channel);
        let mut dispatcher = rt::room!(UberDispatcher);
        UberDispatcher::ctor(&raw mut dispatcher, &raw mut channel as *mut FrontendChannel);
        let _dispatcher = rt::guard(&raw mut dispatcher);
        let mut foo_dispatcher = make_unique_TestDomain_TestChannel_ptr_0(&raw mut channel);
        let _foo_dispatcher = rt::guard(&raw mut foo_dispatcher);
        let foo: *mut TestDomain = foo_dispatcher.get();
        let mut bar_dispatcher = make_unique_TestDomain_TestChannel_ptr_0(&raw mut channel);
        let _bar_dispatcher = rt::guard(&raw mut bar_dispatcher);
        let bar: *mut TestDomain = bar_dispatcher.get();
        {
            let mut t_2 = rt::room!([pair_span_const_u8_span_const_u8; 1]);
            rt::temp!(t_1, vector_pair_span_const_u8_span_const_u8);
            UberDispatcher::WireBackend(
                &raw mut dispatcher,
                SpanFrom(c"Foo".as_ptr()),
                {
                    vector_pair_span_const_u8_span_const_u8::ctor(
                        t_1.p(),
                        initializer_list_pair_span_const_u8_span_const_u8 {
                            __begin_: {
                                t_2 = [pair_span_const_u8_span_const_u8::new_span_const_u8_span_const_u8_0(
                                    SpanFrom(c"Foo.redirect".as_ptr()),
                                    SpanFrom(c"Bar.redirected".as_ptr()),
                                )];
                                &raw const t_2
                            } as *const pair_span_const_u8_span_const_u8,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
                unique_ptr_DomainDispatcher::new_TestDomain_5755(&raw mut foo_dispatcher),
            );
        }
        UberDispatcher::WireBackend(
            &raw mut dispatcher,
            SpanFrom(c"Bar".as_ptr()),
            &rt::scoped(vector_pair_span_const_u8_span_const_u8::new()).0,
            unique_ptr_DomainDispatcher::new_TestDomain_5755(&raw mut bar_dispatcher),
        );
        {
            let mut message = vector_u8::new();
            let _message = rt::guard(&raw mut message);
            ConvertJSONToCBOR(SpanFrom(c"{\"id\":42,\"method\":\"Foo.execute\"}".as_ptr()), &raw mut message);
            rt::large!(dispatchable, Dispatchable);
            Dispatchable::ctor(
                dispatchable,
                SpanFrom_vector_u8_void(&raw const message),
                string_view::__Cr_new_41bb1(),
                &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
            );
            let _dispatchable = rt::guard(dispatchable);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_6, string);
                        rt::temp!(t_5, AssertHelper);
                        Message::ctor(t_3.p());
                        let a_4 = t_3.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_5.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size_: 59,
                            },
                            424,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_6.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dispatchable.ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_6.live()
                            }),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                    return;
                }
            }
            UberDispatcher::Dispatch(&raw mut dispatcher, dispatchable);
        }
        {
            let mut message = vector_u8::new();
            let _message_2 = rt::guard(&raw mut message);
            ConvertJSONToCBOR(SpanFrom(c"{\"id\":43,\"method\":\"Foo.redirect\"}".as_ptr()), &raw mut message);
            rt::large!(dispatchable, Dispatchable);
            Dispatchable::ctor(
                dispatchable,
                SpanFrom_vector_u8_void(&raw const message),
                string_view::__Cr_new_41bb1(),
                &mut rt::scoped(__Cr_function_fn_90cbb::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
            );
            let _dispatchable_2 = rt::guard(dispatchable);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Dispatchable::ok(dispatchable)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_10, string);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_9.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size_: 59,
                            },
                            432,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_10.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dispatchable.ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_10.live()
                            }),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                    return;
                }
            }
            UberDispatcher::Dispatch(&raw mut dispatcher, dispatchable);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_11, vector_string);
                PredicateFormatterFromMatcher_c883::call_vector_string(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_411e(testing_ElementsAre_i8_array_i8_array_ref_5549_81bee(
                        c"execute".as_ptr() as *const [i8; 8],
                    )),
                    c"foo->DispatchedCommands()".as_ptr(),
                    {
                        TestDomain::DispatchedCommands(t_11.p(), foo);
                        t_11.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        435,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_15, vector_i32);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32(ElementsAre_i32(42)),
                    c"foo->ExecutedCommands()".as_ptr(),
                    {
                        TestDomain::ExecutedCommands(t_15.p(), foo);
                        t_15.live()
                    },
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        436,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_19, vector_string);
                PredicateFormatterFromMatcher_c883::call_vector_string(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_411e(testing_ElementsAre_i8_array_i8_array_ref_5549_bb964(
                        c"redirected".as_ptr() as *const [i8; 11],
                    )),
                    c"bar->DispatchedCommands()".as_ptr(),
                    {
                        TestDomain::DispatchedCommands(t_19.p(), bar);
                        t_19.live()
                    },
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        437,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_23, vector_i32);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32(ElementsAre_i32(43)),
                    c"bar->ExecutedCommands()".as_ptr(),
                    {
                        TestDomain::ExecutedCommands(t_23.p(), bar);
                        t_23.live()
                    },
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        438,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const UberDispatcherTest_DispatchingToDomainWithRedirects_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UberDispatcherTest_DispatchingToDomainWithRedirects_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UberDispatcherTest_DispatchingToDomainWithRedirects_Test_test_info_() {
    *UberDispatcherTest_DispatchingToDomainWithRedirects_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_305f);
        string::ctor_0(t_1.p(), c"UberDispatcherTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DispatchingToDomainWithRedirects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    403,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                403,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                403,
            ),
            unique_ptr_305f::release({
                *t_4.p() = make_unique_1023();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UberDispatcherTest_DispatchingToDomainWithRedirects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
