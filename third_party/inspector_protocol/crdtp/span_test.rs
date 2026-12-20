// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/span_test.cc

use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_fcd5_0fcd5, make_unique_T_712, unique_ptr_2fc8, unique_ptr_38da, unique_ptr_490d,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_JsType, vector_string, vector_u16};
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, GenerateNames, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
    TypeParameterizedTest_SpanTest_25ba,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};
use crate::third_party::inspector_protocol::crdtp::span::{
    SpanEquals_span_const_u8, SpanFrom, SpanFrom_T, SpanFrom_string_ref, SpanLessThan_span_const_u8,
};

/// =============================================================================
/// span - sequence of bytes
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTest<T> {
    pub base: Test,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTest_vtable<T> {
    pub destroy: unsafe fn(*mut SpanTest<T>),
    pub delete: unsafe fn(*mut SpanTest<T>),
    pub SetUp: unsafe fn(*mut SpanTest<T>),
    pub TearDown: unsafe fn(*mut SpanTest<T>),
    pub TestBody: unsafe fn(*mut SpanTest<T>),
    pub Setup: unsafe fn(*mut SpanTest<T>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static SpanTest_u8_VTABLE: rt::Const<(rt::VTable<SpanTest_vtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpanTest_vtable::<u8> {
        destroy: SpanTest::<u8>::v8_crdtp_dtor_ffdde,
        delete: |p0| unsafe {
            SpanTest::<u8>::v8_crdtp_dtor_ffdde(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl SpanTest<u8> {
    #[inline]
    pub unsafe fn v8_crdtp_ctor_4997c(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SpanTest_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn v8_crdtp_dtor_ffdde(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static SpanTest_u16_VTABLE: rt::Const<(rt::VTable<SpanTest_vtable<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpanTest_vtable::<u16> {
        destroy: SpanTest::<u16>::v8_crdtp_dtor_891f6,
        delete: |p0| unsafe {
            SpanTest::<u16>::v8_crdtp_dtor_891f6(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl SpanTest<u16> {
    #[inline]
    pub unsafe fn v8_crdtp_ctor_399e5(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SpanTest_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn v8_crdtp_dtor_891f6(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTest_Empty_Test<gtest_TypeParam_> {
    pub base: SpanTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTest_Empty_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SpanTest_Empty_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SpanTest_Empty_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut SpanTest_Empty_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut SpanTest_Empty_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut SpanTest_Empty_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(*mut SpanTest_Empty_Test<gtest_TypeParam_>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static SpanTest_Empty_Test_u8_VTABLE: rt::Const<(rt::VTable<SpanTest_Empty_Test_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpanTest_Empty_Test_vtable::<u8> {
            destroy: SpanTest_Empty_Test::<u8>::v8_crdtp_dtor_75446,
            delete: |p0| unsafe {
                SpanTest_Empty_Test::<u8>::v8_crdtp_dtor_75446(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SpanTest_Empty_Test::<u8>::v8_crdtp_TestBody_83013,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl SpanTest_Empty_Test<u8> {
    #[inline]
    pub unsafe fn v8_crdtp_ctor_0421a(this: *mut Self) {
        SpanTest::<u8>::v8_crdtp_ctor_4997c(this as *mut SpanTest<u8>);
        (*this).base.base.vptr = &raw const SpanTest_Empty_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn v8_crdtp_TestBody_83013(this: *mut Self) {
        let empty = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(empty.empty()),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        23,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"empty.empty()".as_ptr(),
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
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"0u".as_ptr(), c"empty.size()".as_ptr(), &0, &empty.size());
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"empty.size_bytes()".as_ptr(),
                &0,
                &empty.__Cr_size_bytes_const_2662f(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_e8add::<u8>(
                &raw mut gtest_ar,
                c"empty.begin()".as_ptr(),
                c"empty.end()".as_ptr(),
                &empty.begin(),
                &empty.__Cr_end_const_2c54d(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn v8_crdtp_dtor_75446(this: *mut Self) {
        SpanTest::<u8>::v8_crdtp_dtor_ffdde(this as *mut SpanTest<u8>);
    }
}

pub static SpanTest_Empty_Test_u16_VTABLE: rt::Const<(rt::VTable<SpanTest_Empty_Test_vtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpanTest_Empty_Test_vtable::<u16> {
            destroy: SpanTest_Empty_Test::<u16>::v8_crdtp_dtor_2b242,
            delete: |p0| unsafe {
                SpanTest_Empty_Test::<u16>::v8_crdtp_dtor_2b242(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SpanTest_Empty_Test::<u16>::v8_crdtp_TestBody_01e73,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl SpanTest_Empty_Test<u16> {
    #[inline]
    pub unsafe fn v8_crdtp_ctor_76f55(this: *mut Self) {
        SpanTest::<u16>::v8_crdtp_ctor_399e5(this as *mut SpanTest<u16>);
        (*this).base.base.vptr = &raw const SpanTest_Empty_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn v8_crdtp_TestBody_01e73(this: *mut Self) {
        let empty = __Cr_span_af3c9::<u16, *const u16>::__Cr_new_3936d();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(empty.empty()),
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        23,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"empty.empty()".as_ptr(),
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
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"0u".as_ptr(), c"empty.size()".as_ptr(), &0, &empty.size());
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"empty.size_bytes()".as_ptr(),
                &0,
                &empty.__Cr_size_bytes_const_6a7a3(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_e8add::<u16>(
                &raw mut gtest_ar,
                c"empty.begin()".as_ptr(),
                c"empty.end()".as_ptr(),
                &empty.begin(),
                &empty.__Cr_end_const_2c54d(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn v8_crdtp_dtor_2b242(this: *mut Self) {
        SpanTest::<u16>::v8_crdtp_dtor_891f6(this as *mut SpanTest<u16>);
    }
}

pub static gtest_SpanTest_Empty_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_SpanTest_Empty_registered_() {
    *gtest_SpanTest_Empty_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_SpanTest_25ba::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_0ce47(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                    21,
                );
                t_1.live()
            },
            c"SpanTest".as_ptr(),
            c"Empty".as_ptr(),
            0,
            {
                GenerateNames::<u8, u16>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTest_SingleItem_Test<gtest_TypeParam_> {
    pub base: SpanTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTest_SingleItem_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SpanTest_SingleItem_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SpanTest_SingleItem_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut SpanTest_SingleItem_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut SpanTest_SingleItem_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut SpanTest_SingleItem_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(*mut SpanTest_SingleItem_Test<gtest_TypeParam_>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static SpanTest_SingleItem_Test_u8_VTABLE: rt::Const<(rt::VTable<SpanTest_SingleItem_Test_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpanTest_SingleItem_Test_vtable::<u8> {
            destroy: SpanTest_SingleItem_Test::<u8>::v8_crdtp_dtor_ce3eb,
            delete: |p0| unsafe {
                SpanTest_SingleItem_Test::<u8>::v8_crdtp_dtor_ce3eb(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SpanTest_SingleItem_Test::<u8>::v8_crdtp_TestBody_10032,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl SpanTest_SingleItem_Test<u8> {
    #[inline]
    pub unsafe fn v8_crdtp_ctor_ac194(this: *mut Self) {
        SpanTest::<u8>::v8_crdtp_ctor_4997c(this as *mut SpanTest<u8>);
        (*this).base.base.vptr = &raw const SpanTest_SingleItem_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn v8_crdtp_TestBody_10032(this: *mut Self) {
        let mut single_item: u8 = 42;
        let singular = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_87c3f(&raw mut single_item, 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(singular.empty()),
                expected_result: false,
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"singular.empty()".as_ptr(),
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
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"singular.size()".as_ptr(),
                &1,
                &singular.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sizeof(TypeParam)".as_ptr(),
                c"singular.size_bytes()".as_ptr(),
                &size_of::<u8>(),
                &singular.__Cr_size_bytes_const_2662f(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_e8add::<u8>(
                &raw mut gtest_ar,
                c"singular.begin() + 1".as_ptr(),
                c"singular.end()".as_ptr(),
                &singular.begin().__Cr_op_add_isize_const_3e81d(1),
                &singular.__Cr_end_const_2c54d(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"singular[0]".as_ptr(),
                &42,
                singular.__Cr_op_index_usize_const_0f167(0),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn v8_crdtp_dtor_ce3eb(this: *mut Self) {
        SpanTest::<u8>::v8_crdtp_dtor_ffdde(this as *mut SpanTest<u8>);
    }
}

pub static SpanTest_SingleItem_Test_u16_VTABLE: rt::Const<(rt::VTable<SpanTest_SingleItem_Test_vtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpanTest_SingleItem_Test_vtable::<u16> {
            destroy: SpanTest_SingleItem_Test::<u16>::v8_crdtp_dtor_4b9e2,
            delete: |p0| unsafe {
                SpanTest_SingleItem_Test::<u16>::v8_crdtp_dtor_4b9e2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SpanTest_SingleItem_Test::<u16>::v8_crdtp_TestBody_dadb2,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl SpanTest_SingleItem_Test<u16> {
    #[inline]
    pub unsafe fn v8_crdtp_ctor_8fff5(this: *mut Self) {
        SpanTest::<u16>::v8_crdtp_ctor_399e5(this as *mut SpanTest<u16>);
        (*this).base.base.vptr = &raw const SpanTest_SingleItem_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn v8_crdtp_TestBody_dadb2(this: *mut Self) {
        let mut single_item: u16 = 42;
        let singular = __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_usize_439_87c3f(&raw mut single_item, 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(singular.empty()),
                expected_result: false,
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"singular.empty()".as_ptr(),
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
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"singular.size()".as_ptr(),
                &1,
                &singular.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sizeof(TypeParam)".as_ptr(),
                c"singular.size_bytes()".as_ptr(),
                &size_of::<u16>(),
                &singular.__Cr_size_bytes_const_6a7a3(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_e8add::<u16>(
                &raw mut gtest_ar,
                c"singular.begin() + 1".as_ptr(),
                c"singular.end()".as_ptr(),
                &singular.begin().__Cr_op_add_isize_const_3e81d(1),
                &singular.__Cr_end_const_2c54d(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"singular[0]".as_ptr(),
                &42,
                singular.__Cr_op_index_usize_const_0f167(0),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn v8_crdtp_dtor_4b9e2(this: *mut Self) {
        SpanTest::<u16>::v8_crdtp_dtor_891f6(this as *mut SpanTest<u16>);
    }
}

pub static gtest_SpanTest_SingleItem_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_SpanTest_SingleItem_registered_() {
    *gtest_SpanTest_SingleItem_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_SpanTest_25ba::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_ad694(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                    29,
                );
                t_1.live()
            },
            c"SpanTest".as_ptr(),
            c"SingleItem".as_ptr(),
            0,
            {
                GenerateNames::<u8, u16>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTest_FiveItems_Test<gtest_TypeParam_> {
    pub base: SpanTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTest_FiveItems_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SpanTest_FiveItems_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SpanTest_FiveItems_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut SpanTest_FiveItems_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut SpanTest_FiveItems_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut SpanTest_FiveItems_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(*mut SpanTest_FiveItems_Test<gtest_TypeParam_>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static SpanTest_FiveItems_Test_u8_VTABLE: rt::Const<(rt::VTable<SpanTest_FiveItems_Test_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpanTest_FiveItems_Test_vtable::<u8> {
            destroy: SpanTest_FiveItems_Test::<u8>::v8_crdtp_dtor_d8130,
            delete: |p0| unsafe {
                SpanTest_FiveItems_Test::<u8>::v8_crdtp_dtor_d8130(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SpanTest_FiveItems_Test::<u8>::v8_crdtp_TestBody_fd6ea,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl SpanTest_FiveItems_Test<u8> {
    #[inline]
    pub unsafe fn v8_crdtp_ctor_f8ef7(this: *mut Self) {
        SpanTest::<u8>::v8_crdtp_ctor_4997c(this as *mut SpanTest<u8>);
        (*this).base.base.vptr = &raw const SpanTest_FiveItems_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn v8_crdtp_TestBody_fd6ea(this: *mut Self) {
        rt::local!(test_input, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(
            test_input,
            initializer_list::<u8> { __begin_: &[31u8, 32, 33, 34, 35] as *const [u8; 5] as *const u8, __size_: 5 },
        );
        let _test_input = rt::guard(test_input);
        let five_items =
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_87c3f(vector_JsType::data(test_input), 5);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(five_items.empty()),
                expected_result: false,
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"five_items.empty()".as_ptr(),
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
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"five_items.size()".as_ptr(),
                &5,
                &five_items.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sizeof(TypeParam) * 5".as_ptr(),
                c"five_items.size_bytes()".as_ptr(),
                &(size_of::<u8>() * 5),
                &five_items.__Cr_size_bytes_const_2662f(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_e8add::<u8>(
                &raw mut gtest_ar,
                c"five_items.begin() + 5".as_ptr(),
                c"five_items.end()".as_ptr(),
                &five_items.begin().__Cr_op_add_isize_const_3e81d(5),
                &five_items.__Cr_end_const_2c54d(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"31".as_ptr(),
                c"five_items[0]".as_ptr(),
                &31,
                five_items.__Cr_op_index_usize_const_0f167(0),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"32".as_ptr(),
                c"five_items[1]".as_ptr(),
                &32,
                five_items.__Cr_op_index_usize_const_0f167(1),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"five_items[2]".as_ptr(),
                &33,
                five_items.__Cr_op_index_usize_const_0f167(2),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"five_items[3]".as_ptr(),
                &34,
                five_items.__Cr_op_index_usize_const_0f167(3),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"35".as_ptr(),
                c"five_items[4]".as_ptr(),
                &35,
                five_items.__Cr_op_index_usize_const_0f167(4),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        let three_items = five_items.__Cr_subspan_usize_usize_const_b53e7(2, dynamic_extent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"three_items.size()".as_ptr(),
                &3,
                &three_items.size(),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"three_items[0]".as_ptr(),
                &33,
                three_items.__Cr_op_index_usize_const_0f167(0),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"three_items[1]".as_ptr(),
                &34,
                three_items.__Cr_op_index_usize_const_0f167(1),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"35".as_ptr(),
                c"three_items[2]".as_ptr(),
                &35,
                three_items.__Cr_op_index_usize_const_0f167(2),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        let two_items = five_items.__Cr_subspan_usize_usize_const_b53e7(2, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"two_items.size()".as_ptr(),
                &2,
                &two_items.size(),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"two_items[0]".as_ptr(),
                &33,
                two_items.__Cr_op_index_usize_const_0f167(0),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"two_items[1]".as_ptr(),
                &34,
                two_items.__Cr_op_index_usize_const_0f167(1),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn v8_crdtp_dtor_d8130(this: *mut Self) {
        SpanTest::<u8>::v8_crdtp_dtor_ffdde(this as *mut SpanTest<u8>);
    }
}

pub static SpanTest_FiveItems_Test_u16_VTABLE: rt::Const<(rt::VTable<SpanTest_FiveItems_Test_vtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpanTest_FiveItems_Test_vtable::<u16> {
            destroy: SpanTest_FiveItems_Test::<u16>::v8_crdtp_dtor_273c7,
            delete: |p0| unsafe {
                SpanTest_FiveItems_Test::<u16>::v8_crdtp_dtor_273c7(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SpanTest_FiveItems_Test::<u16>::v8_crdtp_TestBody_78f28,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl SpanTest_FiveItems_Test<u16> {
    #[inline]
    pub unsafe fn v8_crdtp_ctor_ad26a(this: *mut Self) {
        SpanTest::<u16>::v8_crdtp_ctor_399e5(this as *mut SpanTest<u16>);
        (*this).base.base.vptr = &raw const SpanTest_FiveItems_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn v8_crdtp_TestBody_78f28(this: *mut Self) {
        rt::local!(test_input, vector_u16);
        vector_u16::__Cr_ctor_T_494ed(
            test_input,
            initializer_list::<u16> { __begin_: &[31u16, 32, 33, 34, 35] as *const [u16; 5] as *const u16, __size_: 5 },
        );
        let _test_input = rt::guard(test_input);
        let five_items =
            __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_usize_439_87c3f(vector_u16::data(test_input), 5);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(five_items.empty()),
                expected_result: false,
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"five_items.empty()".as_ptr(),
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
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"five_items.size()".as_ptr(),
                &5,
                &five_items.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sizeof(TypeParam) * 5".as_ptr(),
                c"five_items.size_bytes()".as_ptr(),
                &(size_of::<u16>() * 5),
                &five_items.__Cr_size_bytes_const_6a7a3(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_e8add::<u16>(
                &raw mut gtest_ar,
                c"five_items.begin() + 5".as_ptr(),
                c"five_items.end()".as_ptr(),
                &five_items.begin().__Cr_op_add_isize_const_3e81d(5),
                &five_items.__Cr_end_const_2c54d(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"31".as_ptr(),
                c"five_items[0]".as_ptr(),
                &31,
                five_items.__Cr_op_index_usize_const_0f167(0),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"32".as_ptr(),
                c"five_items[1]".as_ptr(),
                &32,
                five_items.__Cr_op_index_usize_const_0f167(1),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"five_items[2]".as_ptr(),
                &33,
                five_items.__Cr_op_index_usize_const_0f167(2),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"five_items[3]".as_ptr(),
                &34,
                five_items.__Cr_op_index_usize_const_0f167(3),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"35".as_ptr(),
                c"five_items[4]".as_ptr(),
                &35,
                five_items.__Cr_op_index_usize_const_0f167(4),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        let three_items = five_items.__Cr_subspan_usize_usize_const_b53e7(2, dynamic_extent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"three_items.size()".as_ptr(),
                &3,
                &three_items.size(),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"three_items[0]".as_ptr(),
                &33,
                three_items.__Cr_op_index_usize_const_0f167(0),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"three_items[1]".as_ptr(),
                &34,
                three_items.__Cr_op_index_usize_const_0f167(1),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"35".as_ptr(),
                c"three_items[2]".as_ptr(),
                &35,
                three_items.__Cr_op_index_usize_const_0f167(2),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        let two_items = five_items.__Cr_subspan_usize_usize_const_b53e7(2, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"two_items.size()".as_ptr(),
                &2,
                &two_items.size(),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"two_items[0]".as_ptr(),
                &33,
                two_items.__Cr_op_index_usize_const_0f167(0),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"two_items[1]".as_ptr(),
                &34,
                two_items.__Cr_op_index_usize_const_0f167(1),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn v8_crdtp_dtor_273c7(this: *mut Self) {
        SpanTest::<u16>::v8_crdtp_dtor_891f6(this as *mut SpanTest<u16>);
    }
}

pub static gtest_SpanTest_FiveItems_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_SpanTest_FiveItems_registered_() {
    *gtest_SpanTest_FiveItems_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_SpanTest_25ba::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_f3652(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                    39,
                );
                t_1.live()
            },
            c"SpanTest".as_ptr(),
            c"FiveItems".as_ptr(),
            0,
            {
                GenerateNames::<u8, u16>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTest_FromConstCharAndLiteral_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTest_FromConstCharAndLiteral_Test_vtable {
    pub destroy: unsafe fn(*mut SpanFromTest_FromConstCharAndLiteral_Test),
    pub delete: unsafe fn(*mut SpanFromTest_FromConstCharAndLiteral_Test),
    pub SetUp: unsafe fn(*mut SpanFromTest_FromConstCharAndLiteral_Test),
    pub TearDown: unsafe fn(*mut SpanFromTest_FromConstCharAndLiteral_Test),
    pub TestBody: unsafe fn(*mut SpanFromTest_FromConstCharAndLiteral_Test),
    pub Setup: unsafe fn(*mut SpanFromTest_FromConstCharAndLiteral_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpanFromTest_FromConstCharAndLiteral_Test_VTABLE: rt::Const<(
    rt::VTable<SpanFromTest_FromConstCharAndLiteral_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpanFromTest_FromConstCharAndLiteral_Test_vtable {
        destroy: SpanFromTest_FromConstCharAndLiteral_Test::dtor,
        delete: |p0| unsafe {
            SpanFromTest_FromConstCharAndLiteral_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpanFromTest_FromConstCharAndLiteral_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpanFromTest_FromConstCharAndLiteral_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SpanFromTest_FromConstCharAndLiteral_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Testing this is useful because strlen(nullptr) is undefined.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_u8(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"SpanFrom(nullptr).data()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                SpanFrom(std::ptr::null::<i8>()).data(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"SpanFrom(nullptr).size()".as_ptr(),
                &0,
                &SpanFrom(std::ptr::null::<i8>()).size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let kEmpty: *const i8 = rt::EMPTY.as_ptr();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_i8_ptr_const_i8_ptr(
                &raw mut gtest_ar,
                c"kEmpty".as_ptr(),
                c"reinterpret_cast<const char*>(SpanFrom(kEmpty).data())".as_ptr(),
                &raw const kEmpty,
                &(SpanFrom(kEmpty).data() as *const i8),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"SpanFrom(kEmpty).size()".as_ptr(),
                &0,
                &SpanFrom(kEmpty).size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        let kFoo: *const i8 = c"foo".as_ptr();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_i8_ptr_const_i8_ptr(
                &raw mut gtest_ar,
                c"kFoo".as_ptr(),
                c"reinterpret_cast<const char*>(SpanFrom(kFoo).data())".as_ptr(),
                &raw const kFoo,
                &(SpanFrom(kFoo).data() as *const i8),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"SpanFrom(kFoo).size()".as_ptr(),
                &3,
                &SpanFrom(kFoo).size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"SpanFrom(\"foo\").size()".as_ptr(),
                &3,
                &SpanFrom(c"foo".as_ptr()).size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static SpanFromTest_FromConstCharAndLiteral_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpanFromTest_FromConstCharAndLiteral_Test_test_info_() {
    *SpanFromTest_FromConstCharAndLiteral_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_490d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SpanFromTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FromConstCharAndLiteral".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        62,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                    62,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                    62,
                ),
                unique_ptr_490d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpanFromTest_FromConstCharAndLiteral_Test>>(
                        TestFactoryImpl::<SpanFromTest_FromConstCharAndLiteral_Test>::internal_new_37e68(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SpanFromTest_FromConstCharAndLiteral_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTest_FromVectorUint8AndUint16_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTest_FromVectorUint8AndUint16_Test_vtable {
    pub destroy: unsafe fn(*mut SpanFromTest_FromVectorUint8AndUint16_Test),
    pub delete: unsafe fn(*mut SpanFromTest_FromVectorUint8AndUint16_Test),
    pub SetUp: unsafe fn(*mut SpanFromTest_FromVectorUint8AndUint16_Test),
    pub TearDown: unsafe fn(*mut SpanFromTest_FromVectorUint8AndUint16_Test),
    pub TestBody: unsafe fn(*mut SpanFromTest_FromVectorUint8AndUint16_Test),
    pub Setup: unsafe fn(*mut SpanFromTest_FromVectorUint8AndUint16_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpanFromTest_FromVectorUint8AndUint16_Test_VTABLE: rt::Const<(
    rt::VTable<SpanFromTest_FromVectorUint8AndUint16_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpanFromTest_FromVectorUint8AndUint16_Test_vtable {
        destroy: SpanFromTest_FromVectorUint8AndUint16_Test::dtor,
        delete: |p0| unsafe {
            SpanFromTest_FromVectorUint8AndUint16_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpanFromTest_FromVectorUint8AndUint16_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpanFromTest_FromVectorUint8AndUint16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SpanFromTest_FromVectorUint8AndUint16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(foo, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(
            foo,
            initializer_list::<u8> { __begin_: &[b'f', b'o', b'o'] as *const [u8; 3] as *const u8, __size_: 3 },
        );
        let _foo = rt::guard(foo);
        let foo_span = SpanFrom_T::<u8>(foo);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"foo.size()".as_ptr(),
                c"foo_span.size()".as_ptr(),
                &vector_JsType::size(foo),
                &foo_span.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        rt::local!(bar, vector_u16);
        vector_u16::__Cr_ctor_T_494ed(
            bar,
            initializer_list::<u16> { __begin_: &[0xffu16, 0xef, 0xeb] as *const [u16; 3] as *const u16, __size_: 3 },
        );
        let _bar = rt::guard(bar);
        let bar_span = SpanFrom_T::<u16>(bar);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"bar.size()".as_ptr(),
                c"bar_span.size()".as_ptr(),
                &vector_u16::size(bar),
                &bar_span.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static SpanFromTest_FromVectorUint8AndUint16_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpanFromTest_FromVectorUint8AndUint16_Test_test_info_() {
    *SpanFromTest_FromVectorUint8AndUint16_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fcd5_0fcd5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpanFromTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FromVectorUint8AndUint16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                78,
            ),
            __Cr_unique_ptr_fcd5_0fcd5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpanFromTest_FromVectorUint8AndUint16_Test>>(
                    TestFactoryImpl::<SpanFromTest_FromVectorUint8AndUint16_Test>::internal_new_9d9ce(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpanFromTest_FromVectorUint8AndUint16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTest_FromVectorImplicit_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTest_FromVectorImplicit_Test_vtable {
    pub destroy: unsafe fn(*mut SpanFromTest_FromVectorImplicit_Test),
    pub delete: unsafe fn(*mut SpanFromTest_FromVectorImplicit_Test),
    pub SetUp: unsafe fn(*mut SpanFromTest_FromVectorImplicit_Test),
    pub TearDown: unsafe fn(*mut SpanFromTest_FromVectorImplicit_Test),
    pub TestBody: unsafe fn(*mut SpanFromTest_FromVectorImplicit_Test),
    pub Setup: unsafe fn(*mut SpanFromTest_FromVectorImplicit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpanFromTest_FromVectorImplicit_Test_VTABLE: rt::Const<(
    rt::VTable<SpanFromTest_FromVectorImplicit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpanFromTest_FromVectorImplicit_Test_vtable {
        destroy: SpanFromTest_FromVectorImplicit_Test::dtor,
        delete: |p0| unsafe {
            SpanFromTest_FromVectorImplicit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpanFromTest_FromVectorImplicit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpanFromTest_FromVectorImplicit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SpanFromTest_FromVectorImplicit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(foo, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(
            foo,
            initializer_list::<u8> { __begin_: &[b'f', b'o', b'o'] as *const [u8; 3] as *const u8, __size_: 3 },
        );
        let _foo = rt::guard(foo);
        let foo_span = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_465_12c53(foo);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"foo.size()".as_ptr(),
                c"foo_span.size()".as_ptr(),
                &vector_JsType::size(foo),
                &foo_span.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SpanFromTest_FromVectorImplicit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpanFromTest_FromVectorImplicit_Test_test_info_() {
    *SpanFromTest_FromVectorImplicit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_38da);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpanFromTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FromVectorImplicit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                88,
            ),
            unique_ptr_38da::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SpanFromTest_FromVectorImplicit_Test>>(TestFactoryImpl::<
                        SpanFromTest_FromVectorImplicit_Test,
                    >::internal_new_08095(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpanFromTest_FromVectorImplicit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanComparisons_ByteWiseLexicographicalOrder_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanComparisons_ByteWiseLexicographicalOrder_Test_vtable {
    pub destroy: unsafe fn(*mut SpanComparisons_ByteWiseLexicographicalOrder_Test),
    pub delete: unsafe fn(*mut SpanComparisons_ByteWiseLexicographicalOrder_Test),
    pub SetUp: unsafe fn(*mut SpanComparisons_ByteWiseLexicographicalOrder_Test),
    pub TearDown: unsafe fn(*mut SpanComparisons_ByteWiseLexicographicalOrder_Test),
    pub TestBody: unsafe fn(*mut SpanComparisons_ByteWiseLexicographicalOrder_Test),
    pub Setup:
        unsafe fn(*mut SpanComparisons_ByteWiseLexicographicalOrder_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpanComparisons_ByteWiseLexicographicalOrder_Test_VTABLE: rt::Const<(
    rt::VTable<SpanComparisons_ByteWiseLexicographicalOrder_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpanComparisons_ByteWiseLexicographicalOrder_Test_vtable {
        destroy: SpanComparisons_ByteWiseLexicographicalOrder_Test::dtor,
        delete: |p0| unsafe {
            SpanComparisons_ByteWiseLexicographicalOrder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpanComparisons_ByteWiseLexicographicalOrder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpanComparisons_ByteWiseLexicographicalOrder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SpanComparisons_ByteWiseLexicographicalOrder_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Compare the empty span.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SpanLessThan_span_const_u8(
                    __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d(),
                    __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d(),
                )),
                expected_result: false,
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanLessThan(span<uint8_t>(), span<uint8_t>())".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(SpanEquals_span_const_u8(
                    __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d(),
                    __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanEquals(span<uint8_t>(), span<uint8_t>())".as_ptr(),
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
        // Compare message with itself.
        rt::local!(msg, basic_string<i8>);
        <basic_string<i8>>::ctor_0(msg, c"Hello, world".as_ptr(), rt::zeroed!(allocator<i8>));
        let _msg = rt::guard(msg);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SpanLessThan_span_const_u8(
                    SpanFrom_string_ref(msg),
                    SpanFrom_string_ref(msg),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        101,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanLessThan(SpanFrom(msg), SpanFrom(msg))".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SpanEquals_span_const_u8(
                    SpanFrom_string_ref(msg),
                    SpanFrom_string_ref(msg),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        102,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanEquals(SpanFrom(msg), SpanFrom(msg))".as_ptr(),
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
        // Compare message and copy.
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_17, basic_string<i8>);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(SpanLessThan_span_const_u8(
                        SpanFrom_string_ref(msg),
                        SpanFrom_string_ref({
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_17.p(), msg);
                            t_17.live()
                        }),
                    )),
                    expected_result: false,
                }
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanLessThan(SpanFrom(msg), SpanFrom(std::string(msg)))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_22, basic_string<i8>);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(SpanEquals_span_const_u8(
                        SpanFrom_string_ref(msg),
                        SpanFrom_string_ref({
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_22.p(), msg);
                            t_22.live()
                        }),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, basic_string<i8>);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanEquals(SpanFrom(msg), SpanFrom(std::string(msg)))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        // Compare two messages. |lesser_msg| < |msg| because of the first
        // byte ('A' < 'H').
        rt::local!(lesser_msg, basic_string<i8>);
        <basic_string<i8>>::ctor_0(lesser_msg, c"A lesser message.".as_ptr(), rt::zeroed!(allocator<i8>));
        let _lesser_msg = rt::guard(lesser_msg);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SpanLessThan_span_const_u8(
                    SpanFrom_string_ref(lesser_msg),
                    SpanFrom_string_ref(msg),
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_30, basic_string<i8>);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_30.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanLessThan(SpanFrom(lesser_msg), SpanFrom(msg))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_30.live()
                        }),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SpanLessThan_span_const_u8(
                    SpanFrom_string_ref(msg),
                    SpanFrom_string_ref(lesser_msg),
                )),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_34, basic_string<i8>);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_34.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanLessThan(SpanFrom(msg), SpanFrom(lesser_msg))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_34.live()
                        }),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SpanEquals_span_const_u8(
                    SpanFrom_string_ref(msg),
                    SpanFrom_string_ref(lesser_msg),
                )),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_38, basic_string<i8>);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        113,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_38.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanEquals(SpanFrom(msg), SpanFrom(lesser_msg))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_38.live()
                        }),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
    }
}

pub static SpanComparisons_ByteWiseLexicographicalOrder_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpanComparisons_ByteWiseLexicographicalOrder_Test_test_info_() {
    *SpanComparisons_ByteWiseLexicographicalOrder_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2fc8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpanComparisons".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ByteWiseLexicographicalOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                94,
            ),
            unique_ptr_2fc8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpanComparisons_ByteWiseLexicographicalOrder_Test>>(
                    TestFactoryImpl::<SpanComparisons_ByteWiseLexicographicalOrder_Test>::internal_new_d472f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpanComparisons_ByteWiseLexicographicalOrder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
