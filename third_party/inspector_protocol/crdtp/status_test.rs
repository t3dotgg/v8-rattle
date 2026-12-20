// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/status_test.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_1036, unique_ptr_208d};
use crate::lib::string::basic_string;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Status;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};
use crate::third_party::inspector_protocol::crdtp::status::{Status, error};
use crate::third_party::inspector_protocol::crdtp::status_test_support::{StatusIs, StatusIsOk};

// =============================================================================
// Status and Error codes
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusTest_StatusToASCIIString_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusTest_StatusToASCIIString_Test_vtable {
    pub destroy: unsafe fn(*mut StatusTest_StatusToASCIIString_Test),
    pub delete: unsafe fn(*mut StatusTest_StatusToASCIIString_Test),
    pub SetUp: unsafe fn(*mut StatusTest_StatusToASCIIString_Test),
    pub TearDown: unsafe fn(*mut StatusTest_StatusToASCIIString_Test),
    pub TestBody: unsafe fn(*mut StatusTest_StatusToASCIIString_Test),
    pub Setup: unsafe fn(*mut StatusTest_StatusToASCIIString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatusTest_StatusToASCIIString_Test_VTABLE: rt::Const<(
    rt::VTable<StatusTest_StatusToASCIIString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatusTest_StatusToASCIIString_Test_vtable {
        destroy: StatusTest_StatusToASCIIString_Test::dtor,
        delete: |p0| unsafe {
            StatusTest_StatusToASCIIString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatusTest_StatusToASCIIString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatusTest_StatusToASCIIString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const StatusTest_StatusToASCIIString_Test_VTABLE.0.0.slots as *const rt::Table;
        // =============================================================================
        // Status and Error codes
        // =============================================================================
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ok_status = Status::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<3>(
                    &raw mut gtest_ar,
                    c"\"OK\"".as_ptr(),
                    c"ok_status.ToASCIIString()".as_ptr(),
                    c"OK".as_ptr() as *const [i8; 3],
                    {
                        Status::ToASCIIString(t_1.p(), &raw const ok_status);
                        t_1.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        let json_error = Status::new_Error(error::JSON_PARSER_COLON_EXPECTED, 42);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<36>(
                    &raw mut gtest_ar,
                    c"\"JSON: colon expected at position 42\"".as_ptr(),
                    c"json_error.ToASCIIString()".as_ptr(),
                    c"JSON: colon expected at position 42".as_ptr() as *const [i8; 36],
                    {
                        Status::ToASCIIString(t_5.p(), &raw const json_error);
                        t_5.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                        18,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        let cbor_error = Status::new_Error(error::CBOR_TRAILING_JUNK, 21);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<35>(
                    &raw mut gtest_ar,
                    c"\"CBOR: trailing junk at position 21\"".as_ptr(),
                    c"cbor_error.ToASCIIString()".as_ptr(),
                    c"CBOR: trailing junk at position 21".as_ptr() as *const [i8; 35],
                    {
                        Status::ToASCIIString(t_9.p(), &raw const cbor_error);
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
                        c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static StatusTest_StatusToASCIIString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StatusTest_StatusToASCIIString_Test_test_info_() {
    *StatusTest_StatusToASCIIString_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_208d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatusTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StatusToASCIIString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                14,
            ),
            unique_ptr_208d::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<StatusTest_StatusToASCIIString_Test>>(TestFactoryImpl::<
                        StatusTest_StatusToASCIIString_Test,
                    >::internal_new_b888e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatusTest_StatusToASCIIString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusTest_StatusTestSupport_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusTest_StatusTestSupport_Test_vtable {
    pub destroy: unsafe fn(*mut StatusTest_StatusTestSupport_Test),
    pub delete: unsafe fn(*mut StatusTest_StatusTestSupport_Test),
    pub SetUp: unsafe fn(*mut StatusTest_StatusTestSupport_Test),
    pub TearDown: unsafe fn(*mut StatusTest_StatusTestSupport_Test),
    pub TestBody: unsafe fn(*mut StatusTest_StatusTestSupport_Test),
    pub Setup: unsafe fn(*mut StatusTest_StatusTestSupport_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatusTest_StatusTestSupport_Test_VTABLE: rt::Const<
    (rt::VTable<StatusTest_StatusTestSupport_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatusTest_StatusTestSupport_Test_vtable {
        destroy: StatusTest_StatusTestSupport_Test::dtor,
        delete: |p0| unsafe {
            StatusTest_StatusTestSupport_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatusTest_StatusTestSupport_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatusTest_StatusTestSupport_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const StatusTest_StatusTestSupport_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ok_status = Status::new();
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
                    c"ok_status".as_ptr(),
                    &raw const ok_status,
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
                        c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        let json_error = Status::new_Error(error::JSON_PARSER_COLON_EXPECTED, 42);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, Matcher<Status>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<Status>>);
                MakePredicateFormatterFromMatcher_Matcher_Status(t_6.p(), {
                    StatusIs(t_7.p(), error::JSON_PARSER_COLON_EXPECTED, 42);
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call_Status(
                    &raw mut gtest_ar,
                    t_6.live(),
                    c"json_error".as_ptr(),
                    &raw const json_error,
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
                        c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static StatusTest_StatusTestSupport_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StatusTest_StatusTestSupport_Test_test_info_() {
    *StatusTest_StatusTestSupport_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1036);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatusTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StatusTestSupport".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                23,
            ),
            unique_ptr_1036::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StatusTest_StatusTestSupport_Test>>(TestFactoryImpl::<
                    StatusTest_StatusTestSupport_Test,
                >::internal_new_b69ee(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatusTest_StatusTestSupport_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
