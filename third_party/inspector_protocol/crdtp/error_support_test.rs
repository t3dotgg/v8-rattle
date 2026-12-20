// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/error_support_test.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_90ef, make_unique_a395, unique_ptr_255d, unique_ptr_5456,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupportTest_Empty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupportTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut ErrorSupportTest_Empty_Test),
    pub delete: unsafe fn(*mut ErrorSupportTest_Empty_Test),
    pub SetUp: unsafe fn(*mut ErrorSupportTest_Empty_Test),
    pub TearDown: unsafe fn(*mut ErrorSupportTest_Empty_Test),
    pub TestBody: unsafe fn(*mut ErrorSupportTest_Empty_Test),
    pub Setup: unsafe fn(*mut ErrorSupportTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ErrorSupportTest_Empty_Test_VTABLE: rt::Const<(rt::VTable<ErrorSupportTest_Empty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ErrorSupportTest_Empty_Test_vtable {
            destroy: ErrorSupportTest_Empty_Test::dtor,
            delete: |p0| unsafe {
                ErrorSupportTest_Empty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ErrorSupportTest_Empty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ErrorSupportTest_Empty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ErrorSupportTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut errors = rt::room!(ErrorSupport);
        ErrorSupport::ctor(&raw mut errors);
        let _errors = rt::guard(&raw mut errors);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ErrorSupport::Errors(&raw const errors).empty()),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                            __size_: 64,
                        },
                        15,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"errors.Errors().empty()".as_ptr(),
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

pub static ErrorSupportTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ErrorSupportTest_Empty_Test_test_info_() {
    *ErrorSupportTest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_255d);
        string::ctor_0(t_1.p(), c"ErrorSupportTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    13,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                13,
            ),
            unique_ptr_255d::release({
                *t_4.p() = make_unique_90ef();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ErrorSupportTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupportTest_Nesting_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupportTest_Nesting_Test_vtable {
    pub destroy: unsafe fn(*mut ErrorSupportTest_Nesting_Test),
    pub delete: unsafe fn(*mut ErrorSupportTest_Nesting_Test),
    pub SetUp: unsafe fn(*mut ErrorSupportTest_Nesting_Test),
    pub TearDown: unsafe fn(*mut ErrorSupportTest_Nesting_Test),
    pub TestBody: unsafe fn(*mut ErrorSupportTest_Nesting_Test),
    pub Setup: unsafe fn(*mut ErrorSupportTest_Nesting_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ErrorSupportTest_Nesting_Test_VTABLE: rt::Const<(rt::VTable<ErrorSupportTest_Nesting_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ErrorSupportTest_Nesting_Test_vtable {
            destroy: ErrorSupportTest_Nesting_Test::dtor,
            delete: |p0| unsafe {
                ErrorSupportTest_Nesting_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ErrorSupportTest_Nesting_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ErrorSupportTest_Nesting_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ErrorSupportTest_Nesting_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut errors = rt::room!(ErrorSupport);
        ErrorSupport::ctor(&raw mut errors);
        let _errors = rt::guard(&raw mut errors);
        // Enter field foo, inter element at index 42, enter field bar, and encounter
        // an error there ("something wrong").
        ErrorSupport::Push(&raw mut errors);
        ErrorSupport::SetName(&raw mut errors, c"foo".as_ptr());
        ErrorSupport::Push(&raw mut errors);
        ErrorSupport::SetIndex(&raw mut errors, 42);
        ErrorSupport::Push(&raw mut errors);
        ErrorSupport::SetName(&raw mut errors, c"bar_sibling".as_ptr());
        ErrorSupport::SetName(&raw mut errors, c"bar".as_ptr());
        ErrorSupport::AddError(&raw mut errors, c"something wrong".as_ptr());
        ErrorSupport::Pop(&raw mut errors);
        ErrorSupport::Pop(&raw mut errors);
        // The common case is actually that we'll enter some field, set the name
        // or index, and leave without ever producing an error.
        ErrorSupport::Push(&raw mut errors);
        ErrorSupport::SetName(&raw mut errors, c"no_error_here".as_ptr());
        ErrorSupport::Pop(&raw mut errors);
        ErrorSupport::Push(&raw mut errors);
        ErrorSupport::SetName(&raw mut errors, c"bang".as_ptr());
        ErrorSupport::AddError(&raw mut errors, c"one last error".as_ptr());
        ErrorSupport::Pop(&raw mut errors);
        ErrorSupport::Pop(&raw mut errors);
        let mut out = rt::room!(string);
        string::ctor___wrap_iter_const_u8_ptr_0(
            &raw mut out,
            ErrorSupport::Errors(&raw const errors).begin(),
            ErrorSupport::Errors(&raw const errors).end(),
            rt::zeroed!(allocator_i8),
        );
        let _out = rt::guard(&raw mut out);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_array_string_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415_bf0b1(
                &raw mut gtest_ar,
                c"\"foo.42.bar: something wrong; foo.bang: one last error\"".as_ptr(),
                c"out".as_ptr(),
                c"foo.42.bar: something wrong; foo.bang: one last error".as_ptr() as *const [i8; 54],
                &raw const out,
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
                        c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static ErrorSupportTest_Nesting_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ErrorSupportTest_Nesting_Test_test_info_() {
    *ErrorSupportTest_Nesting_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5456);
        string::ctor_0(t_1.p(), c"ErrorSupportTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Nesting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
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
                c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                18,
            ),
            unique_ptr_5456::release({
                *t_4.p() = make_unique_a395();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ErrorSupportTest_Nesting_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
