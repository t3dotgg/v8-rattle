// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/find_by_first_test.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_5200, unique_ptr_ec08};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_4eb0f, pair_span_const_u8_span_const_u8};
use crate::lib::__vector::vector::{vector_4495, vector_pair_span_const_u8_span_const_u8};
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_TestObject_i8_array_ref_0;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::{FindByFirst, FindByFirst_T};
use crate::third_party::inspector_protocol::crdtp::span::SpanFrom;

/// =============================================================================
/// FindByFirst - Efficient retrieval from a sorted vector.
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirst_SpanBySpan_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirst_SpanBySpan_Test_vtable {
    pub destroy: unsafe fn(*mut FindByFirst_SpanBySpan_Test),
    pub delete: unsafe fn(*mut FindByFirst_SpanBySpan_Test),
    pub SetUp: unsafe fn(*mut FindByFirst_SpanBySpan_Test),
    pub TearDown: unsafe fn(*mut FindByFirst_SpanBySpan_Test),
    pub TestBody: unsafe fn(*mut FindByFirst_SpanBySpan_Test),
    pub Setup: unsafe fn(*mut FindByFirst_SpanBySpan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FindByFirst_SpanBySpan_Test_VTABLE: rt::Const<(rt::VTable<FindByFirst_SpanBySpan_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FindByFirst_SpanBySpan_Test_vtable {
            destroy: FindByFirst_SpanBySpan_Test::dtor,
            delete: |p0| unsafe {
                FindByFirst_SpanBySpan_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FindByFirst_SpanBySpan_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FindByFirst_SpanBySpan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FindByFirst_SpanBySpan_Test_VTABLE.0.0.slots as *const rt::Table;
        // =============================================================================
        // FindByFirst - Efficient retrieval from a sorted vector.
        // =============================================================================
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(sorted_span_by_span, vector_pair_span_const_u8_span_const_u8);
        vector_pair_span_const_u8_span_const_u8::__Cr_ctor_T_05a4d(
            sorted_span_by_span,
            initializer_list::<pair_span_const_u8_span_const_u8> {
                __begin_: &[
                    pair_span_const_u8_span_const_u8::__Cr_new_T_T_155_a811d(
                        SpanFrom(c"foo1".as_ptr()),
                        SpanFrom(c"bar1".as_ptr()),
                    ),
                    pair_span_const_u8_span_const_u8::__Cr_new_T_T_155_a811d(
                        SpanFrom(c"foo2".as_ptr()),
                        SpanFrom(c"bar2".as_ptr()),
                    ),
                    pair_span_const_u8_span_const_u8::__Cr_new_T_T_155_a811d(
                        SpanFrom(c"foo3".as_ptr()),
                        SpanFrom(c"bar3".as_ptr()),
                    ),
                ] as *const [pair_span_const_u8_span_const_u8; 3]
                    as *const pair_span_const_u8_span_const_u8,
                __size_: 3,
            },
        );
        let _sorted_span_by_span = rt::guard(sorted_span_by_span);
        let result = FindByFirst_T::<__Cr_span_af3c9<u8, *const u8>>(
            sorted_span_by_span,
            SpanFrom(c"foo1".as_ptr()),
            SpanFrom(c"not_found".as_ptr()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<5>(
                    &raw mut gtest_ar,
                    c"\"bar1\"".as_ptr(),
                    c"std::string(result.begin(), result.end())".as_ptr(),
                    c"bar1".as_ptr() as *const [i8; 5],
                    {
                        <basic_string<i8>>::ctor___wrap_iter_const_u8_ptr_0(
                            t_1.p(),
                            result.begin(),
                            result.__Cr_end_const_2c54d(),
                            rt::zeroed!(allocator<i8>),
                        );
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
                        c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        let result = FindByFirst_T::<__Cr_span_af3c9<u8, *const u8>>(
            sorted_span_by_span,
            SpanFrom(c"foo3".as_ptr()),
            SpanFrom(c"not_found".as_ptr()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<5>(
                    &raw mut gtest_ar,
                    c"\"bar3\"".as_ptr(),
                    c"std::string(result.begin(), result.end())".as_ptr(),
                    c"bar3".as_ptr() as *const [i8; 5],
                    {
                        <basic_string<i8>>::ctor___wrap_iter_const_u8_ptr_0(
                            t_5.p(),
                            result.begin(),
                            result.__Cr_end_const_2c54d(),
                            rt::zeroed!(allocator<i8>),
                        );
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
                        c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        let result = FindByFirst_T::<__Cr_span_af3c9<u8, *const u8>>(
            sorted_span_by_span,
            SpanFrom(c"baz".as_ptr()),
            SpanFrom(c"not_found".as_ptr()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, basic_string<i8>);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<10>(
                    &raw mut gtest_ar,
                    c"\"not_found\"".as_ptr(),
                    c"std::string(result.begin(), result.end())".as_ptr(),
                    c"not_found".as_ptr() as *const [i8; 10],
                    {
                        <basic_string<i8>>::ctor___wrap_iter_const_u8_ptr_0(
                            t_9.p(),
                            result.begin(),
                            result.__Cr_end_const_2c54d(),
                            rt::zeroed!(allocator<i8>),
                        );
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
                        c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static FindByFirst_SpanBySpan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FindByFirst_SpanBySpan_Test_test_info_() {
    *FindByFirst_SpanBySpan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec08);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FindByFirst".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpanBySpan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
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
                c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                14,
            ),
            unique_ptr_ec08::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FindByFirst_SpanBySpan_Test>>(TestFactoryImpl::<
                    FindByFirst_SpanBySpan_Test,
                >::internal_new_fdd4c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FindByFirst_SpanBySpan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestObject {
    pub message_: basic_string<i8>,
}

impl TestObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).message_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, message: *const basic_string<i8>) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).message_, message);
    }

    #[inline]
    pub unsafe fn message(this: *const Self) -> *const basic_string<i8> { &raw const (*this).message_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirst_ObjectBySpan_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirst_ObjectBySpan_Test_vtable {
    pub destroy: unsafe fn(*mut FindByFirst_ObjectBySpan_Test),
    pub delete: unsafe fn(*mut FindByFirst_ObjectBySpan_Test),
    pub SetUp: unsafe fn(*mut FindByFirst_ObjectBySpan_Test),
    pub TearDown: unsafe fn(*mut FindByFirst_ObjectBySpan_Test),
    pub TestBody: unsafe fn(*mut FindByFirst_ObjectBySpan_Test),
    pub Setup: unsafe fn(*mut FindByFirst_ObjectBySpan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FindByFirst_ObjectBySpan_Test_VTABLE: rt::Const<(rt::VTable<FindByFirst_ObjectBySpan_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FindByFirst_ObjectBySpan_Test_vtable {
            destroy: FindByFirst_ObjectBySpan_Test::dtor,
            delete: |p0| unsafe {
                FindByFirst_ObjectBySpan_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FindByFirst_ObjectBySpan_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FindByFirst_ObjectBySpan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FindByFirst_ObjectBySpan_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut sorted_object_by_span = vector_4495::new();
        let _sorted_object_by_span = rt::guard(&raw mut sorted_object_by_span);
        vector_4495::push_back_pair_span_const_u8_9d38_ref(
            &raw mut sorted_object_by_span,
            &mut rt::scoped(__Cr_make_pair_T_T_525_4eb0f::<__Cr_span_af3c9<u8, *const u8>, TestObject>(
                SpanFrom(c"foo1".as_ptr()),
                &mut rt::scoped(make_unique_TestObject_i8_array_ref_0(c"bar1".as_ptr() as *const [i8; 5])).0,
            ))
            .0,
        );
        vector_4495::push_back_pair_span_const_u8_9d38_ref(
            &raw mut sorted_object_by_span,
            &mut rt::scoped(__Cr_make_pair_T_T_525_4eb0f::<__Cr_span_af3c9<u8, *const u8>, TestObject>(
                SpanFrom(c"foo2".as_ptr()),
                &mut rt::scoped(make_unique_TestObject_i8_array_ref_0(c"bar2".as_ptr() as *const [i8; 5])).0,
            ))
            .0,
        );
        vector_4495::push_back_pair_span_const_u8_9d38_ref(
            &raw mut sorted_object_by_span,
            &mut rt::scoped(__Cr_make_pair_T_T_525_4eb0f::<__Cr_span_af3c9<u8, *const u8>, TestObject>(
                SpanFrom(c"foo3".as_ptr()),
                &mut rt::scoped(make_unique_TestObject_i8_array_ref_0(c"bar3".as_ptr() as *const [i8; 5])).0,
            ))
            .0,
        );
        let result = FindByFirst::<TestObject>(&raw const sorted_object_by_span, SpanFrom(c"foo1".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_168_6fdf1::<TestObject>(result),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        61,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<5>(
                &raw mut gtest_ar,
                c"\"bar1\"".as_ptr(),
                c"result->message()".as_ptr(),
                c"bar1".as_ptr() as *const [i8; 5],
                TestObject::message(result),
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
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let result = FindByFirst::<TestObject>(&raw const sorted_object_by_span, SpanFrom(c"foo3".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_168_6fdf1::<TestObject>(result),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        67,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<5>(
                &raw mut gtest_ar,
                c"\"bar3\"".as_ptr(),
                c"result->message()".as_ptr(),
                c"bar3".as_ptr() as *const [i8; 5],
                TestObject::message(result),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        let result = FindByFirst::<TestObject>(&raw const sorted_object_by_span, SpanFrom(c"baz".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_168_6fdf1::<TestObject>(result),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
    }
}

pub static FindByFirst_ObjectBySpan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FindByFirst_ObjectBySpan_Test_test_info_() {
    *FindByFirst_ObjectBySpan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5200);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FindByFirst".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectBySpan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                49,
            ),
            unique_ptr_5200::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FindByFirst_ObjectBySpan_Test>>(TestFactoryImpl::<
                    FindByFirst_ObjectBySpan_Test,
                >::internal_new_77be5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FindByFirst_ObjectBySpan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
