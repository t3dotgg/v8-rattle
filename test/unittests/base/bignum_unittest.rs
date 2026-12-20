// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/bignum-unittest.cc

use crate::imports::strcmp;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4c51_d4c51, __Cr_unique_ptr_6059_86059, make_unique_T_712, unique_ptr_1d2d, unique_ptr_2aaf,
    unique_ptr_311d, unique_ptr_69f8, unique_ptr_75be, unique_ptr_8156, unique_ptr_b233, unique_ptr_b610,
    unique_ptr_c46c,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::numbers::bignum::Bignum;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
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
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub const kBufferSize: i32 = 1024;

pub unsafe fn AssignHexString(bignum: *mut Bignum, str_: *const i8) {
    Bignum::AssignHexString(bignum, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(str_));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_Assign_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_Assign_Test_vtable {
    pub destroy: unsafe fn(*mut BignumTest_Assign_Test),
    pub delete: unsafe fn(*mut BignumTest_Assign_Test),
    pub SetUp: unsafe fn(*mut BignumTest_Assign_Test),
    pub TearDown: unsafe fn(*mut BignumTest_Assign_Test),
    pub TestBody: unsafe fn(*mut BignumTest_Assign_Test),
    pub Setup: unsafe fn(*mut BignumTest_Assign_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumTest_Assign_Test_VTABLE: rt::Const<(rt::VTable<BignumTest_Assign_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BignumTest_Assign_Test_vtable {
            destroy: BignumTest_Assign_Test::dtor,
            delete: |p0| unsafe {
                BignumTest_Assign_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BignumTest_Assign_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BignumTest_Assign_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumTest_Assign_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, [i8; kBufferSize as usize]);
        rt::local!(bignum, Bignum);
        Bignum::ctor(bignum);
        rt::local!(bignum2, Bignum);
        Bignum::ctor(bignum2);
        Bignum::AssignUInt16(bignum, 0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        29,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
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
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"0\", buffer)".as_ptr(),
                &0,
                &strcmp(c"0".as_ptr(), buffer as *const i8),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 0xA);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"A\", buffer)".as_ptr(),
                &0,
                &strcmp(c"A".as_ptr(), buffer as *const i8),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 0x20);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"20\", buffer)".as_ptr(),
                &0,
                &strcmp(c"20".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        Bignum::AssignUInt64(bignum, 0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        39,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"0\", buffer)".as_ptr(),
                &0,
                &strcmp(c"0".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        Bignum::AssignUInt64(bignum, 0xA);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"A\", buffer)".as_ptr(),
                &0,
                &strcmp(c"A".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        Bignum::AssignUInt64(bignum, 0x20);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_39, basic_string<i8>);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        45,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_39.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_39.live()
                        }),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"20\", buffer)".as_ptr(),
                &0,
                &strcmp(c"20".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        Bignum::AssignUInt64(bignum, 0x100);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, basic_string<i8>);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        48,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"100\", buffer)".as_ptr(),
                &0,
                &strcmp(c"100".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        // The first real test, since this will not fit into one bigit.
        Bignum::AssignUInt64(bignum, 0x12345678);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_53, basic_string<i8>);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        53,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_53.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_53.live()
                        }),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"12345678\", buffer)".as_ptr(),
                &0,
                &strcmp(c"12345678".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        let mut big: usize = 0xFFFF_FFFF_FFFF_FFFF;
        Bignum::AssignUInt64(bignum, big);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, basic_string<i8>);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFFFFFFFFFFF\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFFFFFFFFFFF".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        big = 0x1234_5678_9ABC_DEF0;
        Bignum::AssignUInt64(bignum, big);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_67, basic_string<i8>);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        63,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_67.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_67.live()
                        }),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"123456789ABCDEF0\", buffer)".as_ptr(),
                &0,
                &strcmp(c"123456789ABCDEF0".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        Bignum::AssignBignum(bignum2, bignum);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum2,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_74, basic_string<i8>);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        67,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_74.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum2.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_74.live()
                        }),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"123456789ABCDEF0\", buffer)".as_ptr(),
                &0,
                &strcmp(c"123456789ABCDEF0".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_75, Message);
                    rt::temp!(t_77, AssertHelper);
                    Message::ctor(t_75.p());
                    let a_76 = t_75.live() as *const Message;
                    AssertHelper::ctor(
                        t_77.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_77.live(), a_76);
                }
            }
        }
        AssignHexString(bignum, c"0".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_81, basic_string<i8>);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        71,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_81.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_81.live()
                        }),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"0\", buffer)".as_ptr(),
                &0,
                &strcmp(c"0".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        AssignHexString(bignum, c"123456789ABCDEF0".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_88, basic_string<i8>);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_88.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_88.live()
                        }),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"123456789ABCDEF0\", buffer)".as_ptr(),
                &0,
                &strcmp(c"123456789ABCDEF0".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
    }
}

pub static BignumTest_Assign_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumTest_Assign_Test_test_info_() {
    *BignumTest_Assign_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4c51_d4c51);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BignumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Assign".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                24,
            ),
            __Cr_unique_ptr_4c51_d4c51::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumTest_Assign_Test>>(TestFactoryImpl::<
                    BignumTest_Assign_Test,
                >::internal_new_e9def(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BignumTest_Assign_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_ShiftLeft_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_ShiftLeft_Test_vtable {
    pub destroy: unsafe fn(*mut BignumTest_ShiftLeft_Test),
    pub delete: unsafe fn(*mut BignumTest_ShiftLeft_Test),
    pub SetUp: unsafe fn(*mut BignumTest_ShiftLeft_Test),
    pub TearDown: unsafe fn(*mut BignumTest_ShiftLeft_Test),
    pub TestBody: unsafe fn(*mut BignumTest_ShiftLeft_Test),
    pub Setup: unsafe fn(*mut BignumTest_ShiftLeft_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumTest_ShiftLeft_Test_VTABLE: rt::Const<(rt::VTable<BignumTest_ShiftLeft_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BignumTest_ShiftLeft_Test_vtable {
            destroy: BignumTest_ShiftLeft_Test::dtor,
            delete: |p0| unsafe {
                BignumTest_ShiftLeft_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BignumTest_ShiftLeft_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BignumTest_ShiftLeft_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumTest_ShiftLeft_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, [i8; kBufferSize as usize]);
        rt::local!(bignum, Bignum);
        Bignum::ctor(bignum);
        AssignHexString(bignum, c"0".as_ptr());
        Bignum::ShiftLeft(bignum, 100);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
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
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"0\", buffer)".as_ptr(),
                &0,
                &strcmp(c"0".as_ptr(), buffer as *const i8),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        AssignHexString(bignum, c"1".as_ptr());
        Bignum::ShiftLeft(bignum, 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        89,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"2\", buffer)".as_ptr(),
                &0,
                &strcmp(c"2".as_ptr(), buffer as *const i8),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        AssignHexString(bignum, c"1".as_ptr());
        Bignum::ShiftLeft(bignum, 4);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        94,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        AssignHexString(bignum, c"1".as_ptr());
        Bignum::ShiftLeft(bignum, 32);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        99,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"100000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"100000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        AssignHexString(bignum, c"1".as_ptr());
        Bignum::ShiftLeft(bignum, 64);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        AssignHexString(bignum, c"123456789ABCDEF".as_ptr());
        Bignum::ShiftLeft(bignum, 64);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_39, basic_string<i8>);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_39.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_39.live()
                        }),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"123456789ABCDEF0000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"123456789ABCDEF0000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        Bignum::ShiftLeft(bignum, 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, basic_string<i8>);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"2468ACF13579BDE0000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"2468ACF13579BDE0000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
    }
}

pub static BignumTest_ShiftLeft_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumTest_ShiftLeft_Test_test_info_() {
    *BignumTest_ShiftLeft_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_311d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BignumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                79,
            ),
            unique_ptr_311d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumTest_ShiftLeft_Test>>(TestFactoryImpl::<
                    BignumTest_ShiftLeft_Test,
                >::internal_new_3e942(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BignumTest_ShiftLeft_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_AddBignum_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_AddBignum_Test_vtable {
    pub destroy: unsafe fn(*mut BignumTest_AddBignum_Test),
    pub delete: unsafe fn(*mut BignumTest_AddBignum_Test),
    pub SetUp: unsafe fn(*mut BignumTest_AddBignum_Test),
    pub TearDown: unsafe fn(*mut BignumTest_AddBignum_Test),
    pub TestBody: unsafe fn(*mut BignumTest_AddBignum_Test),
    pub Setup: unsafe fn(*mut BignumTest_AddBignum_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumTest_AddBignum_Test_VTABLE: rt::Const<(rt::VTable<BignumTest_AddBignum_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BignumTest_AddBignum_Test_vtable {
            destroy: BignumTest_AddBignum_Test::dtor,
            delete: |p0| unsafe {
                BignumTest_AddBignum_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BignumTest_AddBignum_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BignumTest_AddBignum_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumTest_AddBignum_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, [i8; kBufferSize as usize]);
        rt::local!(bignum, Bignum);
        Bignum::ctor(bignum);
        rt::local!(other, Bignum);
        Bignum::ctor(other);
        AssignHexString(other, c"1".as_ptr());
        AssignHexString(bignum, c"0".as_ptr());
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        124,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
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
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1".as_ptr(), buffer as *const i8),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        AssignHexString(bignum, c"1".as_ptr());
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"2\", buffer)".as_ptr(),
                &0,
                &strcmp(c"2".as_ptr(), buffer as *const i8),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFF".as_ptr());
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFFFFFFFFF".as_ptr());
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"100000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"100000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        AssignHexString(bignum, c"10000000000000000000000000000000000000000000".as_ptr());
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        144,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10000000000000000000000000000000000000000001\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10000000000000000000000000000000000000000001".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        AssignHexString(other, c"1000000000000".as_ptr());
        AssignHexString(bignum, c"1".as_ptr());
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_39, basic_string<i8>);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        151,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_39.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_39.live()
                        }),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1000000000001\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1000000000001".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFF".as_ptr());
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, basic_string<i8>);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        156,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"100000FFFFFFF\", buffer)".as_ptr(),
                &0,
                &strcmp(c"100000FFFFFFF".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        AssignHexString(bignum, c"10000000000000000000000000000000000000000000".as_ptr());
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_53, basic_string<i8>);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_53.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_53.live()
                        }),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10000000000000000000000000000001000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10000000000000000000000000000001000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF".as_ptr());
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, basic_string<i8>);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        166,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1000000000000000000000000000000FFFFFFFFFFFF\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1000000000000000000000000000000FFFFFFFFFFFF".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 1);
        Bignum::ShiftLeft(bignum, 100);
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_67, basic_string<i8>);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_67.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_67.live()
                        }),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10000000000001000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10000000000001000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        Bignum::ShiftLeft(other, 64);
        // other == "10000000000000000000000000000"

        Bignum::AssignUInt16(bignum, 1);
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_74, basic_string<i8>);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        180,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_74.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_74.live()
                        }),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10000000000000000000000000001\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10000000000000000000000000001".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_75, Message);
                    rt::temp!(t_77, AssertHelper);
                    Message::ctor(t_75.p());
                    let a_76 = t_75.live() as *const Message;
                    AssertHelper::ctor(
                        t_77.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_77.live(), a_76);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFF".as_ptr());
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_81, basic_string<i8>);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_81.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_81.live()
                        }),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1000000000000000000000FFFFFFF\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1000000000000000000000FFFFFFF".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        AssignHexString(bignum, c"10000000000000000000000000000000000000000000".as_ptr());
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_88, basic_string<i8>);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        190,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_88.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_88.live()
                        }),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10000000000000010000000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10000000000000010000000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF".as_ptr());
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_92, Message);
                    rt::temp!(t_95, basic_string<i8>);
                    rt::temp!(t_94, AssertHelper);
                    Message::ctor(t_92.p());
                    let a_93 = t_92.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_94.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        195,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_95.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_95.live()
                        }),
                    );
                    AssertHelper::op_assign(t_94.live(), a_93);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"100000000000000FFFFFFFFFFFFFFFFFFFFFFFFFFFF\", buffer)".as_ptr(),
                &0,
                &strcmp(c"100000000000000FFFFFFFFFFFFFFFFFFFFFFFFFFFF".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_96, Message);
                    rt::temp!(t_98, AssertHelper);
                    Message::ctor(t_96.p());
                    let a_97 = t_96.live() as *const Message;
                    AssertHelper::ctor(
                        t_98.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_98.live(), a_97);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 1);
        Bignum::ShiftLeft(bignum, 100);
        Bignum::AddBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_99, Message);
                    rt::temp!(t_102, basic_string<i8>);
                    rt::temp!(t_101, AssertHelper);
                    Message::ctor(t_99.p());
                    let a_100 = t_99.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_101.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        201,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_102.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_102.live()
                        }),
                    );
                    AssertHelper::op_assign(t_101.live(), a_100);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10010000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10010000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_103, Message);
                    rt::temp!(t_105, AssertHelper);
                    Message::ctor(t_103.p());
                    let a_104 = t_103.live() as *const Message;
                    AssertHelper::ctor(
                        t_105.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_105.live(), a_104);
                }
            }
        }
    }
}

pub static BignumTest_AddBignum_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumTest_AddBignum_Test_test_info_() {
    *BignumTest_AddBignum_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b610);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BignumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddBignum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    116,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                116,
            ),
            unique_ptr_b610::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumTest_AddBignum_Test>>(TestFactoryImpl::<
                    BignumTest_AddBignum_Test,
                >::internal_new_70e27(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BignumTest_AddBignum_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_SubtractBignum_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_SubtractBignum_Test_vtable {
    pub destroy: unsafe fn(*mut BignumTest_SubtractBignum_Test),
    pub delete: unsafe fn(*mut BignumTest_SubtractBignum_Test),
    pub SetUp: unsafe fn(*mut BignumTest_SubtractBignum_Test),
    pub TearDown: unsafe fn(*mut BignumTest_SubtractBignum_Test),
    pub TestBody: unsafe fn(*mut BignumTest_SubtractBignum_Test),
    pub Setup: unsafe fn(*mut BignumTest_SubtractBignum_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumTest_SubtractBignum_Test_VTABLE: rt::Const<(rt::VTable<BignumTest_SubtractBignum_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BignumTest_SubtractBignum_Test_vtable {
            destroy: BignumTest_SubtractBignum_Test::dtor,
            delete: |p0| unsafe {
                BignumTest_SubtractBignum_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BignumTest_SubtractBignum_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BignumTest_SubtractBignum_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumTest_SubtractBignum_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, [i8; kBufferSize as usize]);
        rt::local!(bignum, Bignum);
        Bignum::ctor(bignum);
        rt::local!(other, Bignum);
        Bignum::ctor(other);
        AssignHexString(bignum, c"1".as_ptr());
        AssignHexString(other, c"0".as_ptr());
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        213,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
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
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1".as_ptr(), buffer as *const i8),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        AssignHexString(bignum, c"2".as_ptr());
        AssignHexString(other, c"0".as_ptr());
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        219,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"2\", buffer)".as_ptr(),
                &0,
                &strcmp(c"2".as_ptr(), buffer as *const i8),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        AssignHexString(bignum, c"10000000".as_ptr());
        AssignHexString(other, c"1".as_ptr());
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        225,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFF\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFF".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        AssignHexString(bignum, c"100000000000000".as_ptr());
        AssignHexString(other, c"1".as_ptr());
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        231,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFFFFFFFFF\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFFFFFFFFF".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        AssignHexString(bignum, c"10000000000000000000000000000000000000000001".as_ptr());
        AssignHexString(other, c"1".as_ptr());
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        237,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10000000000000000000000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10000000000000000000000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        AssignHexString(bignum, c"1000000000001".as_ptr());
        AssignHexString(other, c"1000000000000".as_ptr());
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_39, basic_string<i8>);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        243,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_39.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_39.live()
                        }),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        AssignHexString(bignum, c"100000FFFFFFF".as_ptr());
        AssignHexString(other, c"1000000000000".as_ptr());
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, basic_string<i8>);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        249,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFF\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFF".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        250,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        AssignHexString(bignum, c"10000000000000000000000000000001000000000000".as_ptr());
        AssignHexString(other, c"1000000000000".as_ptr());
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_53, basic_string<i8>);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        255,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_53.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_53.live()
                        }),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10000000000000000000000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10000000000000000000000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        256,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        AssignHexString(bignum, c"1000000000000000000000000000000FFFFFFFFFFFF".as_ptr());
        AssignHexString(other, c"1000000000000".as_ptr());
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, basic_string<i8>);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        261,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 1);
        Bignum::ShiftLeft(bignum, 100);
        // "10 0000 0000 0000 0000 0000 0000"
        AssignHexString(other, c"1000000000000".as_ptr());
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_67, basic_string<i8>);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        269,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_67.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_67.live()
                        }),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFFFFFFFF000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFFFFFFFF000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        270,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        AssignHexString(other, c"1000000000000".as_ptr());
        Bignum::ShiftLeft(other, 48);
        // other == "1000000000000000000000000"

        Bignum::AssignUInt16(bignum, 1);
        Bignum::ShiftLeft(bignum, 100);
        // bignum == "10000000000000000000000000"
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_74, basic_string<i8>);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        280,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_74.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_74.live()
                        }),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"F000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"F000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_75, Message);
                    rt::temp!(t_77, AssertHelper);
                    Message::ctor(t_75.p());
                    let a_76 = t_75.live() as *const Message;
                    AssertHelper::ctor(
                        t_77.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_77.live(), a_76);
                }
            }
        }
        Bignum::AssignUInt16(other, 1);
        Bignum::ShiftLeft(other, 35);
        // other == "800000000"
        AssignHexString(bignum, c"FFFFFFF".as_ptr());
        Bignum::ShiftLeft(bignum, 60);
        // bignum = FFFFFFF000000000000000
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_81, basic_string<i8>);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        290,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_81.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_81.live()
                        }),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFEFFFFFF800000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFEFFFFFF800000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        AssignHexString(bignum, c"10000000000000000000000000000000000000000000".as_ptr());
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_88, basic_string<i8>);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        295,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_88.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_88.live()
                        }),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF800000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF800000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        296,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF".as_ptr());
        Bignum::SubtractBignum(bignum, other);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_92, Message);
                    rt::temp!(t_95, basic_string<i8>);
                    rt::temp!(t_94, AssertHelper);
                    Message::ctor(t_92.p());
                    let a_93 = t_92.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_94.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        300,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_95.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_95.live()
                        }),
                    );
                    AssertHelper::op_assign(t_94.live(), a_93);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF7FFFFFFFF\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF7FFFFFFFF".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_96, Message);
                    rt::temp!(t_98, AssertHelper);
                    Message::ctor(t_96.p());
                    let a_97 = t_96.live() as *const Message;
                    AssertHelper::ctor(
                        t_98.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        301,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_98.live(), a_97);
                }
            }
        }
    }
}

pub static BignumTest_SubtractBignum_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumTest_SubtractBignum_Test_test_info_() {
    *BignumTest_SubtractBignum_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_69f8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BignumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubtractBignum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_69f8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumTest_SubtractBignum_Test>>(TestFactoryImpl::<
                    BignumTest_SubtractBignum_Test,
                >::internal_new_cc485(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BignumTest_SubtractBignum_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_MultiplyUInt32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_MultiplyUInt32_Test_vtable {
    pub destroy: unsafe fn(*mut BignumTest_MultiplyUInt32_Test),
    pub delete: unsafe fn(*mut BignumTest_MultiplyUInt32_Test),
    pub SetUp: unsafe fn(*mut BignumTest_MultiplyUInt32_Test),
    pub TearDown: unsafe fn(*mut BignumTest_MultiplyUInt32_Test),
    pub TestBody: unsafe fn(*mut BignumTest_MultiplyUInt32_Test),
    pub Setup: unsafe fn(*mut BignumTest_MultiplyUInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumTest_MultiplyUInt32_Test_VTABLE: rt::Const<(rt::VTable<BignumTest_MultiplyUInt32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BignumTest_MultiplyUInt32_Test_vtable {
            destroy: BignumTest_MultiplyUInt32_Test::dtor,
            delete: |p0| unsafe {
                BignumTest_MultiplyUInt32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BignumTest_MultiplyUInt32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BignumTest_MultiplyUInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumTest_MultiplyUInt32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, [i8; kBufferSize as usize]);
        rt::local!(bignum, Bignum);
        Bignum::ctor(bignum);
        AssignHexString(bignum, c"0".as_ptr());
        Bignum::MultiplyByUInt32(bignum, 0x25);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        310,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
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
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"0\", buffer)".as_ptr(),
                &0,
                &strcmp(c"0".as_ptr(), buffer as *const i8),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        AssignHexString(bignum, c"2".as_ptr());
        Bignum::MultiplyByUInt32(bignum, 5);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        315,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"A\", buffer)".as_ptr(),
                &0,
                &strcmp(c"A".as_ptr(), buffer as *const i8),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        AssignHexString(bignum, c"10000000".as_ptr());
        Bignum::MultiplyByUInt32(bignum, 9);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        320,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"90000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"90000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        AssignHexString(bignum, c"100000000000000".as_ptr());
        Bignum::MultiplyByUInt32(bignum, 0xFFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        325,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFF00000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFF00000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        326,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        AssignHexString(bignum, c"100000000000000".as_ptr());
        Bignum::MultiplyByUInt32(bignum, 0xFFFFFFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFFF00000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFFF00000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        331,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        AssignHexString(bignum, c"1234567ABCD".as_ptr());
        Bignum::MultiplyByUInt32(bignum, 0xFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_39, basic_string<i8>);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        335,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_39.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_39.live()
                        }),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"12333335552433\", buffer)".as_ptr(),
                &0,
                &strcmp(c"12333335552433".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        AssignHexString(bignum, c"1234567ABCD".as_ptr());
        Bignum::MultiplyByUInt32(bignum, 0xFFFFFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, basic_string<i8>);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        340,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"12345679998A985433\", buffer)".as_ptr(),
                &0,
                &strcmp(c"12345679998A985433".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        341,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFFFFFFFFFFF".as_ptr());
        Bignum::MultiplyByUInt32(bignum, 2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_53, basic_string<i8>);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        345,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_53.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_53.live()
                        }),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1FFFFFFFFFFFFFFFE\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1FFFFFFFFFFFFFFFE".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        346,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFFFFFFFFFFF".as_ptr());
        Bignum::MultiplyByUInt32(bignum, 4);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, basic_string<i8>);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"3FFFFFFFFFFFFFFFC\", buffer)".as_ptr(),
                &0,
                &strcmp(c"3FFFFFFFFFFFFFFFC".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFFFFFFFFFFF".as_ptr());
        Bignum::MultiplyByUInt32(bignum, 0xF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_67, basic_string<i8>);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        355,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_67.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_67.live()
                        }),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"EFFFFFFFFFFFFFFF1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"EFFFFFFFFFFFFFFF1".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        356,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFFFFFFFFFFF".as_ptr());
        Bignum::MultiplyByUInt32(bignum, 0xFFFFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_74, basic_string<i8>);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        360,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_74.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_74.live()
                        }),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFEFFFFFFFFFF000001\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFEFFFFFFFFFF000001".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_75, Message);
                    rt::temp!(t_77, AssertHelper);
                    Message::ctor(t_75.p());
                    let a_76 = t_75.live() as *const Message;
                    AssertHelper::ctor(
                        t_77.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_77.live(), a_76);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 1);
        Bignum::ShiftLeft(bignum, 100);
        // "10 0000 0000 0000 0000 0000 0000"
        Bignum::MultiplyByUInt32(bignum, 2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_81, basic_string<i8>);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        367,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_81.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_81.live()
                        }),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"20000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"20000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 1);
        Bignum::ShiftLeft(bignum, 100);
        // "10 0000 0000 0000 0000 0000 0000"
        Bignum::MultiplyByUInt32(bignum, 0xF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_88, basic_string<i8>);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        374,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_88.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_88.live()
                        }),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"F0000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"F0000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        375,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 0xFFFF);
        Bignum::ShiftLeft(bignum, 100);
        // "FFFF0 0000 0000 0000 0000 0000 0000"
        Bignum::MultiplyByUInt32(bignum, 0xFFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_92, Message);
                    rt::temp!(t_95, basic_string<i8>);
                    rt::temp!(t_94, AssertHelper);
                    Message::ctor(t_92.p());
                    let a_93 = t_92.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_94.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        381,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_95.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_95.live()
                        }),
                    );
                    AssertHelper::op_assign(t_94.live(), a_93);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFE00010000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFE00010000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_96, Message);
                    rt::temp!(t_98, AssertHelper);
                    Message::ctor(t_96.p());
                    let a_97 = t_96.live() as *const Message;
                    AssertHelper::ctor(
                        t_98.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_98.live(), a_97);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 0xFFFF);
        Bignum::ShiftLeft(bignum, 100);
        // "FFFF0 0000 0000 0000 0000 0000 0000"
        Bignum::MultiplyByUInt32(bignum, 0xFFFFFFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_99, Message);
                    rt::temp!(t_102, basic_string<i8>);
                    rt::temp!(t_101, AssertHelper);
                    Message::ctor(t_99.p());
                    let a_100 = t_99.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_101.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        388,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_102.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_102.live()
                        }),
                    );
                    AssertHelper::op_assign(t_101.live(), a_100);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFEFFFF00010000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFEFFFF00010000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_103, Message);
                    rt::temp!(t_105, AssertHelper);
                    Message::ctor(t_103.p());
                    let a_104 = t_103.live() as *const Message;
                    AssertHelper::ctor(
                        t_105.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        389,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_105.live(), a_104);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 0xFFFF);
        Bignum::ShiftLeft(bignum, 100);
        // "FFFF0 0000 0000 0000 0000 0000 0000"
        Bignum::MultiplyByUInt32(bignum, 0xFFFFFFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_109, basic_string<i8>);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = t_106.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        395,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_109.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_109.live()
                        }),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFEFFFF00010000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFEFFFF00010000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_110, Message);
                    rt::temp!(t_112, AssertHelper);
                    Message::ctor(t_110.p());
                    let a_111 = t_110.live() as *const Message;
                    AssertHelper::ctor(
                        t_112.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
            }
        }
        Bignum::AssignUInt64(bignum, 15611230384529777);
        Bignum::MultiplyByUInt32(bignum, 10000000);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_113, Message);
                    rt::temp!(t_116, basic_string<i8>);
                    rt::temp!(t_115, AssertHelper);
                    Message::ctor(t_113.p());
                    let a_114 = t_113.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_115.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        400,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_116.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_116.live()
                        }),
                    );
                    AssertHelper::op_assign(t_115.live(), a_114);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"210EDD6D4CDD2580EE80\", buffer)".as_ptr(),
                &0,
                &strcmp(c"210EDD6D4CDD2580EE80".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_117, Message);
                    rt::temp!(t_119, AssertHelper);
                    Message::ctor(t_117.p());
                    let a_118 = t_117.live() as *const Message;
                    AssertHelper::ctor(
                        t_119.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        401,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_119.live(), a_118);
                }
            }
        }
    }
}

pub static BignumTest_MultiplyUInt32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumTest_MultiplyUInt32_Test_test_info_() {
    *BignumTest_MultiplyUInt32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6059_86059);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BignumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultiplyUInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    304,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                304,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                304,
            ),
            __Cr_unique_ptr_6059_86059::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumTest_MultiplyUInt32_Test>>(TestFactoryImpl::<
                    BignumTest_MultiplyUInt32_Test,
                >::internal_new_1aaaa(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BignumTest_MultiplyUInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_MultiplyUInt64_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_MultiplyUInt64_Test_vtable {
    pub destroy: unsafe fn(*mut BignumTest_MultiplyUInt64_Test),
    pub delete: unsafe fn(*mut BignumTest_MultiplyUInt64_Test),
    pub SetUp: unsafe fn(*mut BignumTest_MultiplyUInt64_Test),
    pub TearDown: unsafe fn(*mut BignumTest_MultiplyUInt64_Test),
    pub TestBody: unsafe fn(*mut BignumTest_MultiplyUInt64_Test),
    pub Setup: unsafe fn(*mut BignumTest_MultiplyUInt64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumTest_MultiplyUInt64_Test_VTABLE: rt::Const<(rt::VTable<BignumTest_MultiplyUInt64_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BignumTest_MultiplyUInt64_Test_vtable {
            destroy: BignumTest_MultiplyUInt64_Test::dtor,
            delete: |p0| unsafe {
                BignumTest_MultiplyUInt64_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BignumTest_MultiplyUInt64_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BignumTest_MultiplyUInt64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumTest_MultiplyUInt64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, [i8; kBufferSize as usize]);
        rt::local!(bignum, Bignum);
        Bignum::ctor(bignum);
        AssignHexString(bignum, c"0".as_ptr());
        Bignum::MultiplyByUInt64(bignum, 0x25);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        410,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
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
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"0\", buffer)".as_ptr(),
                &0,
                &strcmp(c"0".as_ptr(), buffer as *const i8),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        411,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        AssignHexString(bignum, c"2".as_ptr());
        Bignum::MultiplyByUInt64(bignum, 5);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        415,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"A\", buffer)".as_ptr(),
                &0,
                &strcmp(c"A".as_ptr(), buffer as *const i8),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        416,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        AssignHexString(bignum, c"10000000".as_ptr());
        Bignum::MultiplyByUInt64(bignum, 9);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        420,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"90000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"90000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        421,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        AssignHexString(bignum, c"100000000000000".as_ptr());
        Bignum::MultiplyByUInt64(bignum, 0xFFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        425,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFF00000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFF00000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        426,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        AssignHexString(bignum, c"100000000000000".as_ptr());
        Bignum::MultiplyByUInt64(bignum, 0xFFFF_FFFF_FFFF_FFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        430,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFFFFFFFFFFF00000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFFFFFFFFFFF00000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        431,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        AssignHexString(bignum, c"1234567ABCD".as_ptr());
        Bignum::MultiplyByUInt64(bignum, 0xFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_39, basic_string<i8>);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        435,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_39.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_39.live()
                        }),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"12333335552433\", buffer)".as_ptr(),
                &0,
                &strcmp(c"12333335552433".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        436,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        AssignHexString(bignum, c"1234567ABCD".as_ptr());
        Bignum::MultiplyByUInt64(bignum, 0xFF_FFFF_FFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, basic_string<i8>);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        440,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1234567ABCBDCBA985433\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1234567ABCBDCBA985433".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        441,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFFFFFFFFFFF".as_ptr());
        Bignum::MultiplyByUInt64(bignum, 2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_53, basic_string<i8>);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        445,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_53.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_53.live()
                        }),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1FFFFFFFFFFFFFFFE\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1FFFFFFFFFFFFFFFE".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        446,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFFFFFFFFFFF".as_ptr());
        Bignum::MultiplyByUInt64(bignum, 4);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, basic_string<i8>);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        450,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"3FFFFFFFFFFFFFFFC\", buffer)".as_ptr(),
                &0,
                &strcmp(c"3FFFFFFFFFFFFFFFC".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        451,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFFFFFFFFFFF".as_ptr());
        Bignum::MultiplyByUInt64(bignum, 0xF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_67, basic_string<i8>);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        455,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_67.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_67.live()
                        }),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"EFFFFFFFFFFFFFFF1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"EFFFFFFFFFFFFFFF1".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        456,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFFFFFFFFFFF".as_ptr());
        Bignum::MultiplyByUInt64(bignum, 0xFFFF_FFFF_FFFF_FFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_74, basic_string<i8>);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        460,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_74.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_74.live()
                        }),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFFFFFFFFFFE0000000000000001\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFFFFFFFFFFE0000000000000001".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_75, Message);
                    rt::temp!(t_77, AssertHelper);
                    Message::ctor(t_75.p());
                    let a_76 = t_75.live() as *const Message;
                    AssertHelper::ctor(
                        t_77.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        461,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_77.live(), a_76);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 1);
        Bignum::ShiftLeft(bignum, 100);
        // "10 0000 0000 0000 0000 0000 0000"
        Bignum::MultiplyByUInt64(bignum, 2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_81, basic_string<i8>);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        467,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_81.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_81.live()
                        }),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"20000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"20000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        468,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 1);
        Bignum::ShiftLeft(bignum, 100);
        // "10 0000 0000 0000 0000 0000 0000"
        Bignum::MultiplyByUInt64(bignum, 0xF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_88, basic_string<i8>);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        474,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_88.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_88.live()
                        }),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"F0000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"F0000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        475,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 0xFFFF);
        Bignum::ShiftLeft(bignum, 100);
        // "FFFF0 0000 0000 0000 0000 0000 0000"
        Bignum::MultiplyByUInt64(bignum, 0xFFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_92, Message);
                    rt::temp!(t_95, basic_string<i8>);
                    rt::temp!(t_94, AssertHelper);
                    Message::ctor(t_92.p());
                    let a_93 = t_92.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_94.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        481,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_95.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_95.live()
                        }),
                    );
                    AssertHelper::op_assign(t_94.live(), a_93);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFE00010000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFE00010000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_96, Message);
                    rt::temp!(t_98, AssertHelper);
                    Message::ctor(t_96.p());
                    let a_97 = t_96.live() as *const Message;
                    AssertHelper::ctor(
                        t_98.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        482,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_98.live(), a_97);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 0xFFFF);
        Bignum::ShiftLeft(bignum, 100);
        // "FFFF0 0000 0000 0000 0000 0000 0000"
        Bignum::MultiplyByUInt64(bignum, 0xFFFFFFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_99, Message);
                    rt::temp!(t_102, basic_string<i8>);
                    rt::temp!(t_101, AssertHelper);
                    Message::ctor(t_99.p());
                    let a_100 = t_99.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_101.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        488,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_102.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_102.live()
                        }),
                    );
                    AssertHelper::op_assign(t_101.live(), a_100);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFEFFFF00010000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFEFFFF00010000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_103, Message);
                    rt::temp!(t_105, AssertHelper);
                    Message::ctor(t_103.p());
                    let a_104 = t_103.live() as *const Message;
                    AssertHelper::ctor(
                        t_105.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        489,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_105.live(), a_104);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 0xFFFF);
        Bignum::ShiftLeft(bignum, 100);
        // "FFFF0 0000 0000 0000 0000 0000 0000"
        Bignum::MultiplyByUInt64(bignum, 0xFFFF_FFFF_FFFF_FFFF);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_109, basic_string<i8>);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = t_106.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        495,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_109.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_109.live()
                        }),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFEFFFFFFFFFFFF00010000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFEFFFFFFFFFFFF00010000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_110, Message);
                    rt::temp!(t_112, AssertHelper);
                    Message::ctor(t_110.p());
                    let a_111 = t_110.live() as *const Message;
                    AssertHelper::ctor(
                        t_112.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        496,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
            }
        }
        Bignum::AssignUInt64(bignum, 15611230384529777);
        Bignum::MultiplyByUInt64(bignum, 0x8AC7_2304_89E8_0000);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_113, Message);
                    rt::temp!(t_116, basic_string<i8>);
                    rt::temp!(t_115, AssertHelper);
                    Message::ctor(t_113.p());
                    let a_114 = t_113.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_115.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        500,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_116.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_116.live()
                        }),
                    );
                    AssertHelper::op_assign(t_115.live(), a_114);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1E10EE4B11D15A7F3DE7F3C7680000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1E10EE4B11D15A7F3DE7F3C7680000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_117, Message);
                    rt::temp!(t_119, AssertHelper);
                    Message::ctor(t_117.p());
                    let a_118 = t_117.live() as *const Message;
                    AssertHelper::ctor(
                        t_119.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        501,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_119.live(), a_118);
                }
            }
        }
    }
}

pub static BignumTest_MultiplyUInt64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumTest_MultiplyUInt64_Test_test_info_() {
    *BignumTest_MultiplyUInt64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_75be);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BignumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultiplyUInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    404,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                404,
            ),
            unique_ptr_75be::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumTest_MultiplyUInt64_Test>>(TestFactoryImpl::<
                    BignumTest_MultiplyUInt64_Test,
                >::internal_new_7b7f4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BignumTest_MultiplyUInt64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_DivideModuloIntBignum_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_DivideModuloIntBignum_Test_vtable {
    pub destroy: unsafe fn(*mut BignumTest_DivideModuloIntBignum_Test),
    pub delete: unsafe fn(*mut BignumTest_DivideModuloIntBignum_Test),
    pub SetUp: unsafe fn(*mut BignumTest_DivideModuloIntBignum_Test),
    pub TearDown: unsafe fn(*mut BignumTest_DivideModuloIntBignum_Test),
    pub TestBody: unsafe fn(*mut BignumTest_DivideModuloIntBignum_Test),
    pub Setup: unsafe fn(*mut BignumTest_DivideModuloIntBignum_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumTest_DivideModuloIntBignum_Test_VTABLE: rt::Const<(
    rt::VTable<BignumTest_DivideModuloIntBignum_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BignumTest_DivideModuloIntBignum_Test_vtable {
        destroy: BignumTest_DivideModuloIntBignum_Test::dtor,
        delete: |p0| unsafe {
            BignumTest_DivideModuloIntBignum_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BignumTest_DivideModuloIntBignum_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BignumTest_DivideModuloIntBignum_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumTest_DivideModuloIntBignum_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, [i8; kBufferSize as usize]);
        rt::local!(bignum, Bignum);
        Bignum::ctor(bignum);
        rt::local!(other, Bignum);
        Bignum::ctor(other);
        rt::local!(third, Bignum);
        Bignum::ctor(third);
        Bignum::AssignUInt16(bignum, 10);
        Bignum::AssignUInt16(other, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"bignum.DivideModuloIntBignum(other)".as_ptr(),
                &5,
                &Bignum::DivideModuloIntBignum(bignum, other),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        512,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        513,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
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
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"0\", buffer)".as_ptr(),
                &0,
                &strcmp(c"0".as_ptr(), buffer as *const i8),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        514,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 10);
        Bignum::ShiftLeft(bignum, 500);
        Bignum::AssignUInt16(other, 2);
        Bignum::ShiftLeft(other, 500);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"bignum.DivideModuloIntBignum(other)".as_ptr(),
                &5,
                &Bignum::DivideModuloIntBignum(bignum, other),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        520,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"0\", buffer)".as_ptr(),
                &0,
                &strcmp(c"0".as_ptr(), buffer as *const i8),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        521,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 11);
        Bignum::AssignUInt16(other, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"bignum.DivideModuloIntBignum(other)".as_ptr(),
                &5,
                &Bignum::DivideModuloIntBignum(bignum, other),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        525,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        526,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_23.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        527,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 10);
        Bignum::ShiftLeft(bignum, 500);
        Bignum::AssignUInt16(other, 1);
        Bignum::AddBignum(bignum, other);
        Bignum::AssignUInt16(other, 2);
        Bignum::ShiftLeft(other, 500);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"bignum.DivideModuloIntBignum(other)".as_ptr(),
                &5,
                &Bignum::DivideModuloIntBignum(bignum, other),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        535,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        536,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        537,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 10);
        Bignum::ShiftLeft(bignum, 500);
        Bignum::AssignBignum(other, bignum);
        Bignum::MultiplyByUInt32(bignum, 0x1234);
        Bignum::AssignUInt16(third, 0xFFF);
        Bignum::AddBignum(bignum, third);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"0x1234".as_ptr(),
                c"bignum.DivideModuloIntBignum(other)".as_ptr(),
                &0x1234,
                &Bignum::DivideModuloIntBignum(bignum, other),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        545,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_43, basic_string<i8>);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        546,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_43.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_43.live()
                        }),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFF\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFF".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        547,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 10);
        AssignHexString(other, c"1234567890".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"bignum.DivideModuloIntBignum(other)".as_ptr(),
                &0,
                &Bignum::DivideModuloIntBignum(bignum, other),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        551,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_53, basic_string<i8>);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        552,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_53.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_53.live()
                        }),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"A\", buffer)".as_ptr(),
                &0,
                &strcmp(c"A".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        553,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        AssignHexString(bignum, c"12345678".as_ptr());
        AssignHexString(other, c"3789012".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"bignum.DivideModuloIntBignum(other)".as_ptr(),
                &5,
                &Bignum::DivideModuloIntBignum(bignum, other),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        557,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_60, Message);
                    rt::temp!(t_63, basic_string<i8>);
                    rt::temp!(t_62, AssertHelper);
                    Message::ctor(t_60.p());
                    let a_61 = t_60.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_62.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        558,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_63.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_63.live()
                        }),
                    );
                    AssertHelper::op_assign(t_62.live(), a_61);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"D9861E\", buffer)".as_ptr(),
                &0,
                &strcmp(c"D9861E".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        559,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        AssignHexString(bignum, c"70000001".as_ptr());
        AssignHexString(other, c"1FFFFFFF".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"bignum.DivideModuloIntBignum(other)".as_ptr(),
                &3,
                &Bignum::DivideModuloIntBignum(bignum, other),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        563,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_73, basic_string<i8>);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        564,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_73.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_73.live()
                        }),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10000004\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10000004".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_74, Message);
                    rt::temp!(t_76, AssertHelper);
                    Message::ctor(t_74.p());
                    let a_75 = t_74.live() as *const Message;
                    AssertHelper::ctor(
                        t_76.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        565,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_76.live(), a_75);
                }
            }
        }
        AssignHexString(bignum, c"28000000".as_ptr());
        AssignHexString(other, c"12A05F20".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"bignum.DivideModuloIntBignum(other)".as_ptr(),
                &2,
                &Bignum::DivideModuloIntBignum(bignum, other),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor(
                        t_79.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        569,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_80, Message);
                    rt::temp!(t_83, basic_string<i8>);
                    rt::temp!(t_82, AssertHelper);
                    Message::ctor(t_80.p());
                    let a_81 = t_80.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_82.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        570,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_83.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_83.live()
                        }),
                    );
                    AssertHelper::op_assign(t_82.live(), a_81);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"2BF41C0\", buffer)".as_ptr(),
                &0,
                &strcmp(c"2BF41C0".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_84, Message);
                    rt::temp!(t_86, AssertHelper);
                    Message::ctor(t_84.p());
                    let a_85 = t_84.live() as *const Message;
                    AssertHelper::ctor(
                        t_86.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        571,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_86.live(), a_85);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 10);
        Bignum::ShiftLeft(bignum, 500);
        Bignum::AssignBignum(other, bignum);
        Bignum::MultiplyByUInt32(bignum, 0x1234);
        Bignum::AssignUInt16(third, 0xFFF);
        Bignum::SubtractBignum(other, third);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"0x1234".as_ptr(),
                c"bignum.DivideModuloIntBignum(other)".as_ptr(),
                &0x1234,
                &Bignum::DivideModuloIntBignum(bignum, other),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_87, Message);
                    rt::temp!(t_89, AssertHelper);
                    Message::ctor(t_87.p());
                    let a_88 = t_87.live() as *const Message;
                    AssertHelper::ctor(
                        t_89.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        579,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_89.live(), a_88);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_90, Message);
                    rt::temp!(t_93, basic_string<i8>);
                    rt::temp!(t_92, AssertHelper);
                    Message::ctor(t_90.p());
                    let a_91 = t_90.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_92.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        580,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_93.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_93.live()
                        }),
                    );
                    AssertHelper::op_assign(t_92.live(), a_91);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1232DCC\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1232DCC".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_94, Message);
                    rt::temp!(t_96, AssertHelper);
                    Message::ctor(t_94.p());
                    let a_95 = t_94.live() as *const Message;
                    AssertHelper::ctor(
                        t_96.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        581,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_96.live(), a_95);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"bignum.DivideModuloIntBignum(other)".as_ptr(),
                &0,
                &Bignum::DivideModuloIntBignum(bignum, other),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        582,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_100, Message);
                    rt::temp!(t_103, basic_string<i8>);
                    rt::temp!(t_102, AssertHelper);
                    Message::ctor(t_100.p());
                    let a_101 = t_100.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_102.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        583,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_103.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_103.live()
                        }),
                    );
                    AssertHelper::op_assign(t_102.live(), a_101);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1232DCC\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1232DCC".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_104, Message);
                    rt::temp!(t_106, AssertHelper);
                    Message::ctor(t_104.p());
                    let a_105 = t_104.live() as *const Message;
                    AssertHelper::ctor(
                        t_106.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        584,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_106.live(), a_105);
                }
            }
        }
    }
}

pub static BignumTest_DivideModuloIntBignum_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumTest_DivideModuloIntBignum_Test_test_info_() {
    *BignumTest_DivideModuloIntBignum_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8156);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BignumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DivideModuloIntBignum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    504,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                504,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                504,
            ),
            unique_ptr_8156::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<BignumTest_DivideModuloIntBignum_Test>>(TestFactoryImpl::<
                        BignumTest_DivideModuloIntBignum_Test,
                    >::internal_new_0e6b0(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BignumTest_DivideModuloIntBignum_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_Compare_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_Compare_Test_vtable {
    pub destroy: unsafe fn(*mut BignumTest_Compare_Test),
    pub delete: unsafe fn(*mut BignumTest_Compare_Test),
    pub SetUp: unsafe fn(*mut BignumTest_Compare_Test),
    pub TearDown: unsafe fn(*mut BignumTest_Compare_Test),
    pub TestBody: unsafe fn(*mut BignumTest_Compare_Test),
    pub Setup: unsafe fn(*mut BignumTest_Compare_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumTest_Compare_Test_VTABLE: rt::Const<(rt::VTable<BignumTest_Compare_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BignumTest_Compare_Test_vtable {
            destroy: BignumTest_Compare_Test::dtor,
            delete: |p0| unsafe {
                BignumTest_Compare_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BignumTest_Compare_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BignumTest_Compare_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumTest_Compare_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(bignum1, Bignum);
        Bignum::ctor(bignum1);
        rt::local!(bignum2, Bignum);
        Bignum::ctor(bignum2);
        Bignum::AssignUInt16(bignum1, 1);
        Bignum::AssignUInt16(bignum2, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &0,
                &Bignum::Compare(bignum1, bignum2),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        592,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::Equal(bignum1, bignum2)),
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        593,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Bignum::Equal(bignum1, bignum2)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::LessEqual(bignum1, bignum2)),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        594,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Bignum::LessEqual(bignum1, bignum2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Bignum::Less(bignum1, bignum2)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        595,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Bignum::Less(bignum1, bignum2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        Bignum::AssignUInt16(bignum1, 0);
        Bignum::AssignUInt16(bignum2, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &-1,
                &Bignum::Compare(bignum1, bignum2),
            );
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        599,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::Compare(bignum2, bignum1)".as_ptr(),
                &1,
                &Bignum::Compare(bignum2, bignum1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        600,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Bignum::Equal(bignum1, bignum2)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        601,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Bignum::Equal(bignum1, bignum2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Bignum::Equal(bignum2, bignum1)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        602,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Bignum::Equal(bignum2, bignum1)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::LessEqual(bignum1, bignum2)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        603,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Bignum::LessEqual(bignum1, bignum2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Bignum::LessEqual(bignum2, bignum1)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        604,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Bignum::LessEqual(bignum2, bignum1)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::Less(bignum1, bignum2)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        605,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Bignum::Less(bignum1, bignum2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Bignum::Less(bignum2, bignum1)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, basic_string<i8>);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        606,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Bignum::Less(bignum2, bignum1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        AssignHexString(bignum1, c"1234567890ABCDEF12345".as_ptr());
        AssignHexString(bignum2, c"1234567890ABCDEF12345".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &0,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        610,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        AssignHexString(bignum1, c"1234567890ABCDEF12345".as_ptr());
        AssignHexString(bignum2, c"1234567890ABCDEF12346".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &-1,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        614,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::Compare(bignum2, bignum1)".as_ptr(),
                &1,
                &Bignum::Compare(bignum2, bignum1),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        615,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        AssignHexString(bignum1, c"1234567890ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(bignum1, 500);
        AssignHexString(bignum2, c"1234567890ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(bignum2, 500);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &0,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        621,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        AssignHexString(bignum1, c"1234567890ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(bignum1, 500);
        AssignHexString(bignum2, c"1234567890ABCDEF12346".as_ptr());
        Bignum::ShiftLeft(bignum2, 500);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &-1,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        627,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::Compare(bignum2, bignum1)".as_ptr(),
                &1,
                &Bignum::Compare(bignum2, bignum1),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        628,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        Bignum::AssignUInt16(bignum1, 1);
        Bignum::ShiftLeft(bignum1, 64);
        AssignHexString(bignum2, c"10000000000000000".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &0,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        633,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::Compare(bignum2, bignum1)".as_ptr(),
                &0,
                &Bignum::Compare(bignum2, bignum1),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        634,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        Bignum::AssignUInt16(bignum1, 1);
        Bignum::ShiftLeft(bignum1, 64);
        AssignHexString(bignum2, c"10000000000000001".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &-1,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        639,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::Compare(bignum2, bignum1)".as_ptr(),
                &1,
                &Bignum::Compare(bignum2, bignum1),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        640,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        Bignum::AssignUInt16(bignum1, 1);
        Bignum::ShiftLeft(bignum1, 96);
        AssignHexString(bignum2, c"10000000000000001".as_ptr());
        Bignum::ShiftLeft(bignum2, 32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &-1,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = t_76.live() as *const Message;
                    AssertHelper::ctor(
                        t_78.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        646,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::Compare(bignum2, bignum1)".as_ptr(),
                &1,
                &Bignum::Compare(bignum2, bignum1),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_79, Message);
                    rt::temp!(t_81, AssertHelper);
                    Message::ctor(t_79.p());
                    let a_80 = t_79.live() as *const Message;
                    AssertHelper::ctor(
                        t_81.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        647,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_81.live(), a_80);
                }
            }
        }
        AssignHexString(bignum1, c"FFFFFFFFFFFFFFFF".as_ptr());
        Bignum::AssignUInt16(bignum2, 1);
        Bignum::ShiftLeft(bignum2, 64);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &-1,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        652,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::Compare(bignum2, bignum1)".as_ptr(),
                &1,
                &Bignum::Compare(bignum2, bignum1),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        653,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        AssignHexString(bignum1, c"FFFFFFFFFFFFFFFF".as_ptr());
        Bignum::ShiftLeft(bignum1, 32);
        Bignum::AssignUInt16(bignum2, 1);
        Bignum::ShiftLeft(bignum2, 96);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &-1,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_88, Message);
                    rt::temp!(t_90, AssertHelper);
                    Message::ctor(t_88.p());
                    let a_89 = t_88.live() as *const Message;
                    AssertHelper::ctor(
                        t_90.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        659,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_90.live(), a_89);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::Compare(bignum2, bignum1)".as_ptr(),
                &1,
                &Bignum::Compare(bignum2, bignum1),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_91, Message);
                    rt::temp!(t_93, AssertHelper);
                    Message::ctor(t_91.p());
                    let a_92 = t_91.live() as *const Message;
                    AssertHelper::ctor(
                        t_93.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        660,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_93.live(), a_92);
                }
            }
        }
        AssignHexString(bignum1, c"FFFFFFFFFFFFFFFF".as_ptr());
        Bignum::ShiftLeft(bignum1, 32);
        Bignum::AssignUInt16(bignum2, 1);
        Bignum::ShiftLeft(bignum2, 95);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &1,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_94, Message);
                    rt::temp!(t_96, AssertHelper);
                    Message::ctor(t_94.p());
                    let a_95 = t_94.live() as *const Message;
                    AssertHelper::ctor(
                        t_96.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        666,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_96.live(), a_95);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::Compare(bignum2, bignum1)".as_ptr(),
                &-1,
                &Bignum::Compare(bignum2, bignum1),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        667,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
            }
        }
        AssignHexString(bignum1, c"FFFFFFFFFFFFFFFF".as_ptr());
        Bignum::ShiftLeft(bignum1, 32);
        Bignum::AssignUInt16(bignum2, 1);
        Bignum::ShiftLeft(bignum2, 100);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &-1,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_100, Message);
                    rt::temp!(t_102, AssertHelper);
                    Message::ctor(t_100.p());
                    let a_101 = t_100.live() as *const Message;
                    AssertHelper::ctor(
                        t_102.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        673,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_102.live(), a_101);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::Compare(bignum2, bignum1)".as_ptr(),
                &1,
                &Bignum::Compare(bignum2, bignum1),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_103, Message);
                    rt::temp!(t_105, AssertHelper);
                    Message::ctor(t_103.p());
                    let a_104 = t_103.live() as *const Message;
                    AssertHelper::ctor(
                        t_105.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        674,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_105.live(), a_104);
                }
            }
        }
        AssignHexString(bignum1, c"100000000000000".as_ptr());
        Bignum::AssignUInt16(bignum2, 1);
        Bignum::ShiftLeft(bignum2, 14 * 4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &0,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = t_106.live() as *const Message;
                    AssertHelper::ctor(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        679,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::Compare(bignum2, bignum1)".as_ptr(),
                &0,
                &Bignum::Compare(bignum2, bignum1),
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_109, Message);
                    rt::temp!(t_111, AssertHelper);
                    Message::ctor(t_109.p());
                    let a_110 = t_109.live() as *const Message;
                    AssertHelper::ctor(
                        t_111.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        680,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_111.live(), a_110);
                }
            }
        }
        AssignHexString(bignum1, c"100000000000001".as_ptr());
        Bignum::AssignUInt16(bignum2, 1);
        Bignum::ShiftLeft(bignum2, 14 * 4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &1,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_112, Message);
                    rt::temp!(t_114, AssertHelper);
                    Message::ctor(t_112.p());
                    let a_113 = t_112.live() as *const Message;
                    AssertHelper::ctor(
                        t_114.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        685,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_114.live(), a_113);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::Compare(bignum2, bignum1)".as_ptr(),
                &-1,
                &Bignum::Compare(bignum2, bignum1),
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_115, Message);
                    rt::temp!(t_117, AssertHelper);
                    Message::ctor(t_115.p());
                    let a_116 = t_115.live() as *const Message;
                    AssertHelper::ctor(
                        t_117.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        686,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_117.live(), a_116);
                }
            }
        }
        AssignHexString(bignum1, c"200000000000000".as_ptr());
        Bignum::AssignUInt16(bignum2, 3);
        Bignum::ShiftLeft(bignum2, 14 * 4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::Compare(bignum1, bignum2)".as_ptr(),
                &-1,
                &Bignum::Compare(bignum1, bignum2),
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_118, Message);
                    rt::temp!(t_120, AssertHelper);
                    Message::ctor(t_118.p());
                    let a_119 = t_118.live() as *const Message;
                    AssertHelper::ctor(
                        t_120.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        691,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_120.live(), a_119);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::Compare(bignum2, bignum1)".as_ptr(),
                &1,
                &Bignum::Compare(bignum2, bignum1),
            );
            let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_121, Message);
                    rt::temp!(t_123, AssertHelper);
                    Message::ctor(t_121.p());
                    let a_122 = t_121.live() as *const Message;
                    AssertHelper::ctor(
                        t_123.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        692,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_123.live(), a_122);
                }
            }
        }
    }
}

pub static BignumTest_Compare_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumTest_Compare_Test_test_info_() {
    *BignumTest_Compare_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b233);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BignumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Compare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    587,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                587,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                587,
            ),
            unique_ptr_b233::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumTest_Compare_Test>>(TestFactoryImpl::<
                    BignumTest_Compare_Test,
                >::internal_new_5dea3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BignumTest_Compare_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_PlusCompare_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_PlusCompare_Test_vtable {
    pub destroy: unsafe fn(*mut BignumTest_PlusCompare_Test),
    pub delete: unsafe fn(*mut BignumTest_PlusCompare_Test),
    pub SetUp: unsafe fn(*mut BignumTest_PlusCompare_Test),
    pub TearDown: unsafe fn(*mut BignumTest_PlusCompare_Test),
    pub TestBody: unsafe fn(*mut BignumTest_PlusCompare_Test),
    pub Setup: unsafe fn(*mut BignumTest_PlusCompare_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumTest_PlusCompare_Test_VTABLE: rt::Const<(rt::VTable<BignumTest_PlusCompare_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BignumTest_PlusCompare_Test_vtable {
            destroy: BignumTest_PlusCompare_Test::dtor,
            delete: |p0| unsafe {
                BignumTest_PlusCompare_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BignumTest_PlusCompare_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BignumTest_PlusCompare_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumTest_PlusCompare_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(a, Bignum);
        Bignum::ctor(a);
        rt::local!(b, Bignum);
        Bignum::ctor(b);
        rt::local!(c, Bignum);
        Bignum::ctor(c);
        Bignum::AssignUInt16(a, 1);
        Bignum::AssignUInt16(b, 0);
        Bignum::AssignUInt16(c, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &0,
                &Bignum::PlusCompare(a, b, c),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        702,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::PlusEqual(a, b, c)),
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        703,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Bignum::PlusEqual(a, b, c)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::PlusLessEqual(a, b, c)),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        704,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Bignum::PlusLessEqual(a, b, c)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Bignum::PlusLess(a, b, c)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        705,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Bignum::PlusLess(a, b, c)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        Bignum::AssignUInt16(a, 0);
        Bignum::AssignUInt16(b, 0);
        Bignum::AssignUInt16(c, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &-1,
                &Bignum::PlusCompare(a, b, c),
            );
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        710,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::PlusCompare(c, b, a)".as_ptr(),
                &1,
                &Bignum::PlusCompare(c, b, a),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        711,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Bignum::PlusEqual(a, b, c)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        712,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Bignum::PlusEqual(a, b, c)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Bignum::PlusEqual(c, b, a)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        713,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Bignum::PlusEqual(c, b, a)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::PlusLessEqual(a, b, c)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        714,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Bignum::PlusLessEqual(a, b, c)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Bignum::PlusLessEqual(c, b, a)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        715,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Bignum::PlusLessEqual(c, b, a)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::PlusLess(a, b, c)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        716,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Bignum::PlusLess(a, b, c)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Bignum::PlusLess(c, b, a)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, basic_string<i8>);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        717,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Bignum::PlusLess(c, b, a)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        AssignHexString(a, c"1234567890ABCDEF12345".as_ptr());
        Bignum::AssignUInt16(b, 1);
        AssignHexString(c, c"1234567890ABCDEF12345".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        722,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        AssignHexString(a, c"1234567890ABCDEF12344".as_ptr());
        Bignum::AssignUInt16(b, 1);
        AssignHexString(c, c"1234567890ABCDEF12345".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &0,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        727,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4);
        AssignHexString(b, c"ABCDEF12345".as_ptr());
        AssignHexString(c, c"1234567890ABCDEF12345".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &0,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        733,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4);
        AssignHexString(b, c"ABCDEF12344".as_ptr());
        AssignHexString(c, c"1234567890ABCDEF12345".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &-1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        739,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4);
        AssignHexString(b, c"ABCDEF12346".as_ptr());
        AssignHexString(c, c"1234567890ABCDEF12345".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        745,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        AssignHexString(a, c"1234567891".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4);
        AssignHexString(b, c"ABCDEF12345".as_ptr());
        AssignHexString(c, c"1234567890ABCDEF12345".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        751,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        AssignHexString(a, c"1234567889".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4);
        AssignHexString(b, c"ABCDEF12345".as_ptr());
        AssignHexString(c, c"1234567890ABCDEF12345".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &-1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        757,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(b, 32);
        AssignHexString(c, c"1234567890ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(c, 32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &0,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        765,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12344".as_ptr());
        Bignum::ShiftLeft(b, 32);
        AssignHexString(c, c"1234567890ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(c, 32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &-1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        773,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12346".as_ptr());
        Bignum::ShiftLeft(b, 32);
        AssignHexString(c, c"1234567890ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(c, 32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        781,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        AssignHexString(a, c"1234567891".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(b, 32);
        AssignHexString(c, c"1234567890ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(c, 32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = t_76.live() as *const Message;
                    AssertHelper::ctor(
                        t_78.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        789,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
            }
        }
        AssignHexString(a, c"1234567889".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(b, 32);
        AssignHexString(c, c"1234567890ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(c, 32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &-1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_79, Message);
                    rt::temp!(t_81, AssertHelper);
                    Message::ctor(t_79.p());
                    let a_80 = t_79.live() as *const Message;
                    AssertHelper::ctor(
                        t_81.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        797,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_81.live(), a_80);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(b, 32);
        AssignHexString(c, c"1234567890ABCDEF1234500000000".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &0,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        804,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12344".as_ptr());
        Bignum::ShiftLeft(b, 32);
        AssignHexString(c, c"1234567890ABCDEF1234500000000".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &-1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        811,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12346".as_ptr());
        Bignum::ShiftLeft(b, 32);
        AssignHexString(c, c"1234567890ABCDEF1234500000000".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_88, Message);
                    rt::temp!(t_90, AssertHelper);
                    Message::ctor(t_88.p());
                    let a_89 = t_88.live() as *const Message;
                    AssertHelper::ctor(
                        t_90.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        818,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_90.live(), a_89);
                }
            }
        }
        AssignHexString(a, c"1234567891".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(b, 32);
        AssignHexString(c, c"1234567890ABCDEF1234500000000".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_91, Message);
                    rt::temp!(t_93, AssertHelper);
                    Message::ctor(t_91.p());
                    let a_92 = t_91.live() as *const Message;
                    AssertHelper::ctor(
                        t_93.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        825,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_93.live(), a_92);
                }
            }
        }
        AssignHexString(a, c"1234567889".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(b, 32);
        AssignHexString(c, c"1234567890ABCDEF1234500000000".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &-1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_94, Message);
                    rt::temp!(t_96, AssertHelper);
                    Message::ctor(t_94.p());
                    let a_95 = t_94.live() as *const Message;
                    AssertHelper::ctor(
                        t_96.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        832,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_96.live(), a_95);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12345".as_ptr());
        AssignHexString(c, c"123456789000000000ABCDEF12345".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &0,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        838,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12346".as_ptr());
        AssignHexString(c, c"123456789000000000ABCDEF12345".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_100, Message);
                    rt::temp!(t_102, AssertHelper);
                    Message::ctor(t_100.p());
                    let a_101 = t_100.live() as *const Message;
                    AssertHelper::ctor(
                        t_102.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        844,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_102.live(), a_101);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12344".as_ptr());
        AssignHexString(c, c"123456789000000000ABCDEF12345".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &-1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_103, Message);
                    rt::temp!(t_105, AssertHelper);
                    Message::ctor(t_103.p());
                    let a_104 = t_103.live() as *const Message;
                    AssertHelper::ctor(
                        t_105.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        850,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_105.live(), a_104);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(b, 16);
        AssignHexString(c, c"12345678900000ABCDEF123450000".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &0,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = t_106.live() as *const Message;
                    AssertHelper::ctor(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        857,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12344".as_ptr());
        Bignum::ShiftLeft(b, 16);
        AssignHexString(c, c"12345678900000ABCDEF123450000".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &-1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_109, Message);
                    rt::temp!(t_111, AssertHelper);
                    Message::ctor(t_109.p());
                    let a_110 = t_109.live() as *const Message;
                    AssertHelper::ctor(
                        t_111.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        864,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_111.live(), a_110);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12345".as_ptr());
        Bignum::ShiftLeft(b, 16);
        AssignHexString(c, c"12345678900000ABCDEF123450001".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &-1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_112, Message);
                    rt::temp!(t_114, AssertHelper);
                    Message::ctor(t_112.p());
                    let a_113 = t_112.live() as *const Message;
                    AssertHelper::ctor(
                        t_114.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        871,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_114.live(), a_113);
                }
            }
        }
        AssignHexString(a, c"1234567890".as_ptr());
        Bignum::ShiftLeft(a, 11 * 4 + 32);
        AssignHexString(b, c"ABCDEF12346".as_ptr());
        Bignum::ShiftLeft(b, 16);
        AssignHexString(c, c"12345678900000ABCDEF123450000".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"+1".as_ptr(),
                c"Bignum::PlusCompare(a, b, c)".as_ptr(),
                &1,
                &Bignum::PlusCompare(a, b, c),
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_115, Message);
                    rt::temp!(t_117, AssertHelper);
                    Message::ctor(t_115.p());
                    let a_116 = t_115.live() as *const Message;
                    AssertHelper::ctor(
                        t_117.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        878,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_117.live(), a_116);
                }
            }
        }
    }
}

pub static BignumTest_PlusCompare_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumTest_PlusCompare_Test_test_info_() {
    *BignumTest_PlusCompare_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c46c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BignumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PlusCompare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    695,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                695,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                695,
            ),
            unique_ptr_c46c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumTest_PlusCompare_Test>>(TestFactoryImpl::<
                    BignumTest_PlusCompare_Test,
                >::internal_new_6d4b8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BignumTest_PlusCompare_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_Square_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_Square_Test_vtable {
    pub destroy: unsafe fn(*mut BignumTest_Square_Test),
    pub delete: unsafe fn(*mut BignumTest_Square_Test),
    pub SetUp: unsafe fn(*mut BignumTest_Square_Test),
    pub TearDown: unsafe fn(*mut BignumTest_Square_Test),
    pub TestBody: unsafe fn(*mut BignumTest_Square_Test),
    pub Setup: unsafe fn(*mut BignumTest_Square_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumTest_Square_Test_VTABLE: rt::Const<(rt::VTable<BignumTest_Square_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BignumTest_Square_Test_vtable {
            destroy: BignumTest_Square_Test::dtor,
            delete: |p0| unsafe {
                BignumTest_Square_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BignumTest_Square_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BignumTest_Square_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumTest_Square_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(bignum, Bignum);
        Bignum::ctor(bignum);
        rt::local!(buffer, [i8; kBufferSize as usize]);
        Bignum::AssignUInt16(bignum, 1);
        Bignum::Square(bignum);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        887,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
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
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1".as_ptr(), buffer as *const i8),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        888,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 2);
        Bignum::Square(bignum);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        892,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"4\", buffer)".as_ptr(),
                &0,
                &strcmp(c"4".as_ptr(), buffer as *const i8),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        893,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        Bignum::AssignUInt16(bignum, 10);
        Bignum::Square(bignum);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        897,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"64\", buffer)".as_ptr(),
                &0,
                &strcmp(c"64".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        898,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFF".as_ptr());
        Bignum::Square(bignum);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        902,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFE0000001\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFE0000001".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        903,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        AssignHexString(bignum, c"FFFFFFFFFFFFFF".as_ptr());
        Bignum::Square(bignum);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        907,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"FFFFFFFFFFFFFE00000000000001\", buffer)".as_ptr(),
                &0,
                &strcmp(c"FFFFFFFFFFFFFE00000000000001".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        908,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
    }
}

pub static BignumTest_Square_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumTest_Square_Test_test_info_() {
    *BignumTest_Square_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d2d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BignumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Square".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    881,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                881,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                881,
            ),
            unique_ptr_1d2d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumTest_Square_Test>>(TestFactoryImpl::<
                    BignumTest_Square_Test,
                >::internal_new_bfad0(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BignumTest_Square_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_AssignPowerUInt16_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTest_AssignPowerUInt16_Test_vtable {
    pub destroy: unsafe fn(*mut BignumTest_AssignPowerUInt16_Test),
    pub delete: unsafe fn(*mut BignumTest_AssignPowerUInt16_Test),
    pub SetUp: unsafe fn(*mut BignumTest_AssignPowerUInt16_Test),
    pub TearDown: unsafe fn(*mut BignumTest_AssignPowerUInt16_Test),
    pub TestBody: unsafe fn(*mut BignumTest_AssignPowerUInt16_Test),
    pub Setup: unsafe fn(*mut BignumTest_AssignPowerUInt16_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumTest_AssignPowerUInt16_Test_VTABLE: rt::Const<
    (rt::VTable<BignumTest_AssignPowerUInt16_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BignumTest_AssignPowerUInt16_Test_vtable {
        destroy: BignumTest_AssignPowerUInt16_Test::dtor,
        delete: |p0| unsafe {
            BignumTest_AssignPowerUInt16_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BignumTest_AssignPowerUInt16_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BignumTest_AssignPowerUInt16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumTest_AssignPowerUInt16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(bignum, Bignum);
        Bignum::ctor(bignum);
        rt::local!(buffer, [i8; kBufferSize as usize]);
        Bignum::AssignPowerUInt16(bignum, 1, 0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        916,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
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
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1".as_ptr(), buffer as *const i8),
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
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        917,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 1, 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        920,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1".as_ptr(), buffer as *const i8),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        921,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 1, 2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        924,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        925,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 2, 0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        928,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        929,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 2, 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        932,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"2\", buffer)".as_ptr(),
                &0,
                &strcmp(c"2".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        933,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 2, 2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_39, basic_string<i8>);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        936,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_39.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_39.live()
                        }),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"4\", buffer)".as_ptr(),
                &0,
                &strcmp(c"4".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        937,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 16, 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, basic_string<i8>);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        940,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        941,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 16, 2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_53, basic_string<i8>);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        944,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_53.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_53.live()
                        }),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"100\", buffer)".as_ptr(),
                &0,
                &strcmp(c"100".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        945,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 16, 5);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, basic_string<i8>);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        948,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"100000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"100000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        949,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 16, 8);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_67, basic_string<i8>);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        952,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_67.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_67.live()
                        }),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"100000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"100000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        953,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 16, 16);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_74, basic_string<i8>);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        956,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_74.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_74.live()
                        }),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_75, Message);
                    rt::temp!(t_77, AssertHelper);
                    Message::ctor(t_75.p());
                    let a_76 = t_75.live() as *const Message;
                    AssertHelper::ctor(
                        t_77.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        957,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_77.live(), a_76);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 16, 30);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_81, basic_string<i8>);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        960,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_81.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_81.live()
                        }),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1000000000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1000000000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        961,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 10, 0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_88, basic_string<i8>);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        964,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_88.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_88.live()
                        }),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        965,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 10, 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_92, Message);
                    rt::temp!(t_95, basic_string<i8>);
                    rt::temp!(t_94, AssertHelper);
                    Message::ctor(t_92.p());
                    let a_93 = t_92.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_94.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        968,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_95.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_95.live()
                        }),
                    );
                    AssertHelper::op_assign(t_94.live(), a_93);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"A\", buffer)".as_ptr(),
                &0,
                &strcmp(c"A".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_96, Message);
                    rt::temp!(t_98, AssertHelper);
                    Message::ctor(t_96.p());
                    let a_97 = t_96.live() as *const Message;
                    AssertHelper::ctor(
                        t_98.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        969,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_98.live(), a_97);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 10, 2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_99, Message);
                    rt::temp!(t_102, basic_string<i8>);
                    rt::temp!(t_101, AssertHelper);
                    Message::ctor(t_99.p());
                    let a_100 = t_99.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_101.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        972,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_102.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_102.live()
                        }),
                    );
                    AssertHelper::op_assign(t_101.live(), a_100);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"64\", buffer)".as_ptr(),
                &0,
                &strcmp(c"64".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_103, Message);
                    rt::temp!(t_105, AssertHelper);
                    Message::ctor(t_103.p());
                    let a_104 = t_103.live() as *const Message;
                    AssertHelper::ctor(
                        t_105.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        973,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_105.live(), a_104);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 10, 5);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_109, basic_string<i8>);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = t_106.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        976,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_109.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_109.live()
                        }),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"186A0\", buffer)".as_ptr(),
                &0,
                &strcmp(c"186A0".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_110, Message);
                    rt::temp!(t_112, AssertHelper);
                    Message::ctor(t_110.p());
                    let a_111 = t_110.live() as *const Message;
                    AssertHelper::ctor(
                        t_112.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        977,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 10, 8);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_113, Message);
                    rt::temp!(t_116, basic_string<i8>);
                    rt::temp!(t_115, AssertHelper);
                    Message::ctor(t_113.p());
                    let a_114 = t_113.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_115.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        980,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_116.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_116.live()
                        }),
                    );
                    AssertHelper::op_assign(t_115.live(), a_114);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"5F5E100\", buffer)".as_ptr(),
                &0,
                &strcmp(c"5F5E100".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_117, Message);
                    rt::temp!(t_119, AssertHelper);
                    Message::ctor(t_117.p());
                    let a_118 = t_117.live() as *const Message;
                    AssertHelper::ctor(
                        t_119.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        981,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_119.live(), a_118);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 10, 16);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_120, Message);
                    rt::temp!(t_123, basic_string<i8>);
                    rt::temp!(t_122, AssertHelper);
                    Message::ctor(t_120.p());
                    let a_121 = t_120.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_122.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        984,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_123.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_123.live()
                        }),
                    );
                    AssertHelper::op_assign(t_122.live(), a_121);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"2386F26FC10000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"2386F26FC10000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_124, Message);
                    rt::temp!(t_126, AssertHelper);
                    Message::ctor(t_124.p());
                    let a_125 = t_124.live() as *const Message;
                    AssertHelper::ctor(
                        t_126.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        985,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_126.live(), a_125);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 10, 30);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_127, Message);
                    rt::temp!(t_130, basic_string<i8>);
                    rt::temp!(t_129, AssertHelper);
                    Message::ctor(t_127.p());
                    let a_128 = t_127.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_129.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        988,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_130.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_130.live()
                        }),
                    );
                    AssertHelper::op_assign(t_129.live(), a_128);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"C9F2C9CD04674EDEA40000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"C9F2C9CD04674EDEA40000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_131, Message);
                    rt::temp!(t_133, AssertHelper);
                    Message::ctor(t_131.p());
                    let a_132 = t_131.live() as *const Message;
                    AssertHelper::ctor(
                        t_133.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        989,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_133.live(), a_132);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 10, 31);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_134, Message);
                    rt::temp!(t_137, basic_string<i8>);
                    rt::temp!(t_136, AssertHelper);
                    Message::ctor(t_134.p());
                    let a_135 = t_134.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_136.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        992,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_137.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_137.live()
                        }),
                    );
                    AssertHelper::op_assign(t_136.live(), a_135);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"7E37BE2022C0914B2680000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"7E37BE2022C0914B2680000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_138, Message);
                    rt::temp!(t_140, AssertHelper);
                    Message::ctor(t_138.p());
                    let a_139 = t_138.live() as *const Message;
                    AssertHelper::ctor(
                        t_140.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        993,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_140.live(), a_139);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 2, 0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_141, Message);
                    rt::temp!(t_144, basic_string<i8>);
                    rt::temp!(t_143, AssertHelper);
                    Message::ctor(t_141.p());
                    let a_142 = t_141.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_143.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        996,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_144.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_144.live()
                        }),
                    );
                    AssertHelper::op_assign(t_143.live(), a_142);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_145, Message);
                    rt::temp!(t_147, AssertHelper);
                    Message::ctor(t_145.p());
                    let a_146 = t_145.live() as *const Message;
                    AssertHelper::ctor(
                        t_147.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        997,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_147.live(), a_146);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 2, 100);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_148, Message);
                    rt::temp!(t_151, basic_string<i8>);
                    rt::temp!(t_150, AssertHelper);
                    Message::ctor(t_148.p());
                    let a_149 = t_148.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_150.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        1000,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_151.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_151.live()
                        }),
                    );
                    AssertHelper::op_assign(t_150.live(), a_149);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"10000000000000000000000000\", buffer)".as_ptr(),
                &0,
                &strcmp(c"10000000000000000000000000".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_152, Message);
                    rt::temp!(t_154, AssertHelper);
                    Message::ctor(t_152.p());
                    let a_153 = t_152.live() as *const Message;
                    AssertHelper::ctor(
                        t_154.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        1001,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_154.live(), a_153);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 17, 0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_155, Message);
                    rt::temp!(t_158, basic_string<i8>);
                    rt::temp!(t_157, AssertHelper);
                    Message::ctor(t_155.p());
                    let a_156 = t_155.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_157.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        1004,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_158.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_158.live()
                        }),
                    );
                    AssertHelper::op_assign(t_157.live(), a_156);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(\"1\", buffer)".as_ptr(),
                &0,
                &strcmp(c"1".as_ptr(), buffer as *const i8),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_159, Message);
                    rt::temp!(t_161, AssertHelper);
                    Message::ctor(t_159.p());
                    let a_160 = t_159.live() as *const Message;
                    AssertHelper::ctor(
                        t_161.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        1005,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_161.live(), a_160);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 17, 99);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_162, Message);
                    rt::temp!(t_165, basic_string<i8>);
                    rt::temp!(t_164, AssertHelper);
                    Message::ctor(t_162.p());
                    let a_163 = t_162.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_164.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        1008,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_165.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_165.live()
                        }),
                    );
                    AssertHelper::op_assign(t_164.live(), a_163);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"strcmp(\"1942BB9853FAD924A3D4DD92B89B940E0207BEF05DB9C26BC1B757\" \"80BE0C5A2C2990E02A681224F34ED68558CE4C6E33760931\", buffer)".as_ptr(), &0, &strcmp(c"1942BB9853FAD924A3D4DD92B89B940E0207BEF05DB9C26BC1B75780BE0C5A2C2990E02A681224F34ED68558CE4C6E33760931".as_ptr(), buffer as *const i8));
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_166, Message);
                    rt::temp!(t_168, AssertHelper);
                    Message::ctor(t_166.p());
                    let a_167 = t_166.live() as *const Message;
                    AssertHelper::ctor(
                        t_168.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        1011,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_168.live(), a_167);
                }
            }
        }
        Bignum::AssignPowerUInt16(bignum, 0xFFFF, 99);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Bignum::ToHexString(
                    bignum,
                    buffer as *mut i8,
                    kBufferSize,
                )),
                expected_result: true,
            };
            let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_169, Message);
                    rt::temp!(t_172, basic_string<i8>);
                    rt::temp!(t_171, AssertHelper);
                    Message::ctor(t_169.p());
                    let a_170 = t_169.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_171.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        1014,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_172.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bignum.ToHexString(buffer, kBufferSize)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_172.live()
                        }),
                    );
                    AssertHelper::op_assign(t_171.live(), a_170);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"strcmp(\"FF9D12F09B886C54E77E7439C7D2DED2D34F669654C0C2B6B8C288250\" \"5A2211D0E3DC9A61831349EAE674B11D56E3049D7BD79DAAD6C9FA2BA\" \"528E3A794299F2EE9146A324DAFE3E88967A0358233B543E233E575B9\" \"DD4E3AA7942146426C328FF55BFD5C45E0901B1629260AF9AE2F310C5\" \"50959FAF305C30116D537D80CF6EBDBC15C5694062AF1AC3D956D0A41\" \"B7E1B79FF11E21D83387A1CE1F5882B31E4B5D8DE415BDBE6854466DF\" \"343362267A7E8833119D31D02E18DB5B0E8F6A64B0ED0D0062FFFF\", buffer)".as_ptr(), &0, &strcmp(c"FF9D12F09B886C54E77E7439C7D2DED2D34F669654C0C2B6B8C2882505A2211D0E3DC9A61831349EAE674B11D56E3049D7BD79DAAD6C9FA2BA528E3A794299F2EE9146A324DAFE3E88967A0358233B543E233E575B9DD4E3AA7942146426C328FF55BFD5C45E0901B1629260AF9AE2F310C550959FAF305C30116D537D80CF6EBDBC15C5694062AF1AC3D956D0A41B7E1B79FF11E21D83387A1CE1F5882B31E4B5D8DE415BDBE6854466DF343362267A7E8833119D31D02E18DB5B0E8F6A64B0ED0D0062FFFF".as_ptr(), buffer as *const i8));
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_173, Message);
                    rt::temp!(t_175, AssertHelper);
                    Message::ctor(t_173.p());
                    let a_174 = t_173.live() as *const Message;
                    AssertHelper::ctor(
                        t_175.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                        1023,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_175.live(), a_174);
                }
            }
        }
    }
}

pub static BignumTest_AssignPowerUInt16_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumTest_AssignPowerUInt16_Test_test_info_() {
    *BignumTest_AssignPowerUInt16_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2aaf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BignumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssignPowerUInt16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    911,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                911,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bignum-unittest.cc".as_ptr(),
                911,
            ),
            unique_ptr_2aaf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumTest_AssignPowerUInt16_Test>>(TestFactoryImpl::<
                    BignumTest_AssignPowerUInt16_Test,
                >::internal_new_1b53d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BignumTest_AssignPowerUInt16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
