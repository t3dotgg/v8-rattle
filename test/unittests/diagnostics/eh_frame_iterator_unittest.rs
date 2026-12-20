// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/diagnostics/eh-frame-iterator-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_b380, unique_ptr_bb38, unique_ptr_d7f4, unique_ptr_f60f, unique_ptr_f99f,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::diagnostics::eh_frame::EhFrameIterator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_EhFrameIteratorTest;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest_vtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTest),
    pub delete: unsafe fn(*mut EhFrameIteratorTest),
    pub SetUp: unsafe fn(*mut EhFrameIteratorTest),
    pub TearDown: unsafe fn(*mut EhFrameIteratorTest),
    pub TestBody: unsafe fn(*mut EhFrameIteratorTest),
    pub Setup: unsafe fn(*mut EhFrameIteratorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameIteratorTest_VTABLE: rt::Const<(rt::VTable<EhFrameIteratorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EhFrameIteratorTest_vtable {
            destroy: EhFrameIteratorTest::dtor,
            delete: |p0| unsafe {
                EhFrameIteratorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl EhFrameIteratorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const EhFrameIteratorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest_Values_Test {
    pub base: EhFrameIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest_Values_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTest_Values_Test),
    pub delete: unsafe fn(*mut EhFrameIteratorTest_Values_Test),
    pub SetUp: unsafe fn(*mut EhFrameIteratorTest_Values_Test),
    pub TearDown: unsafe fn(*mut EhFrameIteratorTest_Values_Test),
    pub TestBody: unsafe fn(*mut EhFrameIteratorTest_Values_Test),
    pub Setup: unsafe fn(*mut EhFrameIteratorTest_Values_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameIteratorTest_Values_Test_VTABLE: rt::Const<(rt::VTable<EhFrameIteratorTest_Values_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EhFrameIteratorTest_Values_Test_vtable {
            destroy: EhFrameIteratorTest_Values_Test::dtor,
            delete: |p0| unsafe {
                EhFrameIteratorTest_Values_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: EhFrameIteratorTest_Values_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl EhFrameIteratorTest_Values_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameIteratorTest::ctor(this as *mut EhFrameIteratorTest);
        (*this).base.base.vptr = &raw const EhFrameIteratorTest_Values_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Assuming little endian.
        let mut iterator = EhFrameIterator::new(
            &raw const (*EhFrameIteratorTest_Values_Test_TestBody_kEncoded.p())[0],
            (&raw const (*EhFrameIteratorTest_Values_Test_TestBody_kEncoded.p())[0]).add(size_of::<[u8; 7]>()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0xDEADC0DE".as_ptr(),
                c"iterator.GetNextUInt32()".as_ptr(),
                &0xDEADC0DE,
                &EhFrameIterator::GetNextUInt32(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"0xBEEF".as_ptr(),
                c"iterator.GetNextUInt16()".as_ptr(),
                &0xBEEF,
                &EhFrameIterator::GetNextUInt16(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        26,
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
                c"0xFF".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &0xFF,
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EhFrameIterator::Done(&raw const iterator)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        28,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.Done()".as_ptr(),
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
    }
}

pub static EhFrameIteratorTest_Values_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameIteratorTest_Values_Test_test_info_() {
    *EhFrameIteratorTest_Values_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d7f4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Values".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            GetTypeId_EhFrameIteratorTest(),
            SuiteApiResolver::<EhFrameIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<EhFrameIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                21,
            ),
            unique_ptr_d7f4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameIteratorTest_Values_Test>>(TestFactoryImpl::<
                    EhFrameIteratorTest_Values_Test,
                >::internal_new_ca04a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameIteratorTest_Values_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameIteratorTest::dtor(this as *mut EhFrameIteratorTest); }
}

/// Assuming little endian.
pub static EhFrameIteratorTest_Values_Test_TestBody_kEncoded: rt::Const<[u8; 7]> =
    rt::Const::new([0xDE, 0xC0, 0xAD, 0xDE, 0xEF, 0xBE, 0xFF]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest_Skip_Test {
    pub base: EhFrameIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest_Skip_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTest_Skip_Test),
    pub delete: unsafe fn(*mut EhFrameIteratorTest_Skip_Test),
    pub SetUp: unsafe fn(*mut EhFrameIteratorTest_Skip_Test),
    pub TearDown: unsafe fn(*mut EhFrameIteratorTest_Skip_Test),
    pub TestBody: unsafe fn(*mut EhFrameIteratorTest_Skip_Test),
    pub Setup: unsafe fn(*mut EhFrameIteratorTest_Skip_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameIteratorTest_Skip_Test_VTABLE: rt::Const<(rt::VTable<EhFrameIteratorTest_Skip_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EhFrameIteratorTest_Skip_Test_vtable {
            destroy: EhFrameIteratorTest_Skip_Test::dtor,
            delete: |p0| unsafe {
                EhFrameIteratorTest_Skip_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: EhFrameIteratorTest_Skip_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl EhFrameIteratorTest_Skip_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameIteratorTest::ctor(this as *mut EhFrameIteratorTest);
        (*this).base.base.vptr = &raw const EhFrameIteratorTest_Skip_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut iterator = EhFrameIterator::new(
            &raw const (*EhFrameIteratorTest_Skip_Test_TestBody_kEncoded.p())[0],
            (&raw const (*EhFrameIteratorTest_Skip_Test_TestBody_kEncoded.p())[0]).add(size_of::<[u8; 4]>()),
        );
        EhFrameIterator::Skip(&raw mut iterator, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"iterator.GetCurrentOffset()".as_ptr(),
                &2,
                &EhFrameIterator::GetCurrentOffset(&raw const iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        35,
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
                c"0xC0".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &0xC0,
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        EhFrameIterator::Skip(&raw mut iterator, 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EhFrameIterator::Done(&raw const iterator)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        38,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.Done()".as_ptr(),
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
    }
}

pub static EhFrameIteratorTest_Skip_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameIteratorTest_Skip_Test_test_info_() {
    *EhFrameIteratorTest_Skip_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb38);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Skip".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    31,
                );
                t_2.live()
            },
            GetTypeId_EhFrameIteratorTest(),
            SuiteApiResolver::<EhFrameIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver::<EhFrameIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                31,
            ),
            unique_ptr_bb38::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameIteratorTest_Skip_Test>>(TestFactoryImpl::<
                    EhFrameIteratorTest_Skip_Test,
                >::internal_new_967da(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameIteratorTest_Skip_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameIteratorTest::dtor(this as *mut EhFrameIteratorTest); }
}

pub static EhFrameIteratorTest_Skip_Test_TestBody_kEncoded: rt::Const<[u8; 4]> =
    rt::Const::new([0xDE, 0xAD, 0xC0, 0xDE]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest_ULEB128Decoding_Test {
    pub base: EhFrameIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest_ULEB128Decoding_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTest_ULEB128Decoding_Test),
    pub delete: unsafe fn(*mut EhFrameIteratorTest_ULEB128Decoding_Test),
    pub SetUp: unsafe fn(*mut EhFrameIteratorTest_ULEB128Decoding_Test),
    pub TearDown: unsafe fn(*mut EhFrameIteratorTest_ULEB128Decoding_Test),
    pub TestBody: unsafe fn(*mut EhFrameIteratorTest_ULEB128Decoding_Test),
    pub Setup: unsafe fn(*mut EhFrameIteratorTest_ULEB128Decoding_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameIteratorTest_ULEB128Decoding_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameIteratorTest_ULEB128Decoding_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameIteratorTest_ULEB128Decoding_Test_vtable {
        destroy: EhFrameIteratorTest_ULEB128Decoding_Test::dtor,
        delete: |p0| unsafe {
            EhFrameIteratorTest_ULEB128Decoding_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameIteratorTest_ULEB128Decoding_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameIteratorTest_ULEB128Decoding_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameIteratorTest::ctor(this as *mut EhFrameIteratorTest);
        (*this).base.base.vptr =
            &raw const EhFrameIteratorTest_ULEB128Decoding_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut iterator = EhFrameIterator::new(
            &raw const (*EhFrameIteratorTest_ULEB128Decoding_Test_TestBody_kEncoded.p())[0],
            (&raw const (*EhFrameIteratorTest_ULEB128Decoding_Test_TestBody_kEncoded.p())[0]).add(size_of::<[u8; 3]>()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"624485u".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &624485,
                &EhFrameIterator::GetNextULeb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EhFrameIterator::Done(&raw const iterator)),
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
                            __data_: c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        45,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.Done()".as_ptr(),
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
    }
}

pub static EhFrameIteratorTest_ULEB128Decoding_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameIteratorTest_ULEB128Decoding_Test_test_info_() {
    *EhFrameIteratorTest_ULEB128Decoding_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f99f);
            <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ULEB128Decoding".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        41,
                    );
                    t_2.live()
                },
                GetTypeId_EhFrameIteratorTest(),
                SuiteApiResolver::<EhFrameIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                    41,
                ),
                SuiteApiResolver::<EhFrameIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                    41,
                ),
                unique_ptr_f99f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameIteratorTest_ULEB128Decoding_Test>>(
                        TestFactoryImpl::<EhFrameIteratorTest_ULEB128Decoding_Test>::internal_new_67ae3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl EhFrameIteratorTest_ULEB128Decoding_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameIteratorTest::dtor(this as *mut EhFrameIteratorTest); }
}

pub static EhFrameIteratorTest_ULEB128Decoding_Test_TestBody_kEncoded: rt::Const<[u8; 3]> =
    rt::Const::new([0xE5, 0x8E, 0x26]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest_SLEB128DecodingPositive_Test {
    pub base: EhFrameIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest_SLEB128DecodingPositive_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTest_SLEB128DecodingPositive_Test),
    pub delete: unsafe fn(*mut EhFrameIteratorTest_SLEB128DecodingPositive_Test),
    pub SetUp: unsafe fn(*mut EhFrameIteratorTest_SLEB128DecodingPositive_Test),
    pub TearDown: unsafe fn(*mut EhFrameIteratorTest_SLEB128DecodingPositive_Test),
    pub TestBody: unsafe fn(*mut EhFrameIteratorTest_SLEB128DecodingPositive_Test),
    pub Setup:
        unsafe fn(*mut EhFrameIteratorTest_SLEB128DecodingPositive_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameIteratorTest_SLEB128DecodingPositive_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameIteratorTest_SLEB128DecodingPositive_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameIteratorTest_SLEB128DecodingPositive_Test_vtable {
        destroy: EhFrameIteratorTest_SLEB128DecodingPositive_Test::dtor,
        delete: |p0| unsafe {
            EhFrameIteratorTest_SLEB128DecodingPositive_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameIteratorTest_SLEB128DecodingPositive_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameIteratorTest_SLEB128DecodingPositive_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameIteratorTest::ctor(this as *mut EhFrameIteratorTest);
        (*this).base.base.vptr =
            &raw const EhFrameIteratorTest_SLEB128DecodingPositive_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut iterator = EhFrameIterator::new(
            &raw const (*EhFrameIteratorTest_SLEB128DecodingPositive_Test_TestBody_kEncoded.p())[0],
            (&raw const (*EhFrameIteratorTest_SLEB128DecodingPositive_Test_TestBody_kEncoded.p())[0])
                .add(size_of::<[u8; 3]>()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"624485".as_ptr(),
                c"iterator.GetNextSLeb128()".as_ptr(),
                &624485,
                &EhFrameIterator::GetNextSLeb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EhFrameIterator::Done(&raw const iterator)),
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
                            __data_: c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.Done()".as_ptr(),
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
    }
}

pub static EhFrameIteratorTest_SLEB128DecodingPositive_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameIteratorTest_SLEB128DecodingPositive_Test_test_info_() {
    *EhFrameIteratorTest_SLEB128DecodingPositive_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b380);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SLEB128DecodingPositive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    48,
                );
                t_2.live()
            },
            GetTypeId_EhFrameIteratorTest(),
            SuiteApiResolver::<EhFrameIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                48,
            ),
            SuiteApiResolver::<EhFrameIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                48,
            ),
            unique_ptr_b380::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameIteratorTest_SLEB128DecodingPositive_Test>>(
                    TestFactoryImpl::<EhFrameIteratorTest_SLEB128DecodingPositive_Test>::internal_new_6e096(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameIteratorTest_SLEB128DecodingPositive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameIteratorTest::dtor(this as *mut EhFrameIteratorTest); }
}

pub static EhFrameIteratorTest_SLEB128DecodingPositive_Test_TestBody_kEncoded: rt::Const<[u8; 3]> =
    rt::Const::new([0xE5, 0x8E, 0x26]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest_SLEB128DecodingNegative_Test {
    pub base: EhFrameIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest_SLEB128DecodingNegative_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTest_SLEB128DecodingNegative_Test),
    pub delete: unsafe fn(*mut EhFrameIteratorTest_SLEB128DecodingNegative_Test),
    pub SetUp: unsafe fn(*mut EhFrameIteratorTest_SLEB128DecodingNegative_Test),
    pub TearDown: unsafe fn(*mut EhFrameIteratorTest_SLEB128DecodingNegative_Test),
    pub TestBody: unsafe fn(*mut EhFrameIteratorTest_SLEB128DecodingNegative_Test),
    pub Setup:
        unsafe fn(*mut EhFrameIteratorTest_SLEB128DecodingNegative_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameIteratorTest_SLEB128DecodingNegative_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameIteratorTest_SLEB128DecodingNegative_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameIteratorTest_SLEB128DecodingNegative_Test_vtable {
        destroy: EhFrameIteratorTest_SLEB128DecodingNegative_Test::dtor,
        delete: |p0| unsafe {
            EhFrameIteratorTest_SLEB128DecodingNegative_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameIteratorTest_SLEB128DecodingNegative_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameIteratorTest_SLEB128DecodingNegative_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameIteratorTest::ctor(this as *mut EhFrameIteratorTest);
        (*this).base.base.vptr =
            &raw const EhFrameIteratorTest_SLEB128DecodingNegative_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut iterator = EhFrameIterator::new(
            &raw const (*EhFrameIteratorTest_SLEB128DecodingNegative_Test_TestBody_kEncoded.p())[0],
            (&raw const (*EhFrameIteratorTest_SLEB128DecodingNegative_Test_TestBody_kEncoded.p())[0])
                .add(size_of::<[u8; 3]>()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-624485".as_ptr(),
                c"iterator.GetNextSLeb128()".as_ptr(),
                &-624485,
                &EhFrameIterator::GetNextSLeb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EhFrameIterator::Done(&raw const iterator)),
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
                            __data_: c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        59,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.Done()".as_ptr(),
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
    }
}

pub static EhFrameIteratorTest_SLEB128DecodingNegative_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameIteratorTest_SLEB128DecodingNegative_Test_test_info_() {
    *EhFrameIteratorTest_SLEB128DecodingNegative_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f60f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SLEB128DecodingNegative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            GetTypeId_EhFrameIteratorTest(),
            SuiteApiResolver::<EhFrameIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<EhFrameIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_f60f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameIteratorTest_SLEB128DecodingNegative_Test>>(
                    TestFactoryImpl::<EhFrameIteratorTest_SLEB128DecodingNegative_Test>::internal_new_7e075(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameIteratorTest_SLEB128DecodingNegative_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameIteratorTest::dtor(this as *mut EhFrameIteratorTest); }
}

pub static EhFrameIteratorTest_SLEB128DecodingNegative_Test_TestBody_kEncoded: rt::Const<[u8; 3]> =
    rt::Const::new([0x9B, 0xF1, 0x59]);
