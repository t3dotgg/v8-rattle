// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/diagnostics/eh-frame-iterator-unittest.cc

use crate::lib::memory::{
    UniquePtrEhFrameIteratorTestSLEB128DecodingNegativeTest, UniquePtrEhFrameIteratorTestSLEB128DecodingPositiveTest,
    UniquePtrEhFrameIteratorTestSkipTest, UniquePtrEhFrameIteratorTestULEB128DecodingTest,
    UniquePtrEhFrameIteratorTestValuesTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::diagnostics::eh_frame::EhFrameIterator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_eh_frame_iterator_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest {
    pub base: Test,
}

impl EhFrameIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const EH_FRAME_ITERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestVtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTest),
    pub delete: unsafe fn(*mut EhFrameIteratorTest),
    pub set_up: unsafe fn(*mut EhFrameIteratorTest),
    pub tear_down: unsafe fn(*mut EhFrameIteratorTest),
    pub test_body: unsafe fn(*mut EhFrameIteratorTest),
    pub setup: unsafe fn(*mut EhFrameIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_ITERATOR_TEST_VTABLE: rt::Const<(rt::VTable<EhFrameIteratorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EhFrameIteratorTestVtable {
            destroy: EhFrameIteratorTest::destroy,
            delete: |p0| unsafe {
                EhFrameIteratorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestValuesTest {
    pub base: EhFrameIteratorTest,
}

impl EhFrameIteratorTestValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Assuming little endian.
        let mut iterator = EhFrameIterator::new(
            &raw const (*TEST_BODY_ENCODED.p())[0],
            (&raw const (*TEST_BODY_ENCODED.p())[0]).add(size_of::<[u8; 7]>()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0xDEADC0DE".as_ptr(),
                c"iterator.GetNextUInt32()".as_ptr(),
                &0xDEADC0DE,
                &EhFrameIterator::get_next_uint32(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"0xBEEF".as_ptr(),
                c"iterator.GetNextUInt16()".as_ptr(),
                &0xBEEF,
                &EhFrameIterator::get_next_uint16(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        26,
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
                c"0xFF".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &0xFF,
                &EhFrameIterator::get_next_byte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(EhFrameIterator::done(&raw const iterator)),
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
                            __data: c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        28,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.Done()".as_ptr(),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameIteratorTestValuesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Values".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_eh_frame_iterator_test(),
            SuiteApiResolver::<EhFrameIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<EhFrameIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                21,
            ),
            UniquePtrEhFrameIteratorTestValuesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameIteratorTestValuesTest>>(
                    TestFactoryImplVtable::<EhFrameIteratorTestValuesTest>::new_eh_frame_iterator_test_values_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Assuming little endian.
pub static TEST_BODY_ENCODED: rt::Const<[u8; 7]> = rt::Const::new([0xDE, 0xC0, 0xAD, 0xDE, 0xEF, 0xBE, 0xFF]);

impl EhFrameIteratorTestValuesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameIteratorTest::construct(this as *mut EhFrameIteratorTest);
        (*this).base.base.vptr = &raw const EH_FRAME_ITERATOR_TEST_VALUES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameIteratorTest::destroy(this as *mut EhFrameIteratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestValuesTestVtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTestValuesTest),
    pub delete: unsafe fn(*mut EhFrameIteratorTestValuesTest),
    pub set_up: unsafe fn(*mut EhFrameIteratorTestValuesTest),
    pub tear_down: unsafe fn(*mut EhFrameIteratorTestValuesTest),
    pub test_body: unsafe fn(*mut EhFrameIteratorTestValuesTest),
    pub setup: unsafe fn(*mut EhFrameIteratorTestValuesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_ITERATOR_TEST_VALUES_TEST_VTABLE: rt::Const<(rt::VTable<EhFrameIteratorTestValuesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EhFrameIteratorTestValuesTestVtable {
            destroy: EhFrameIteratorTestValuesTest::destroy,
            delete: |p0| unsafe {
                EhFrameIteratorTestValuesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: EhFrameIteratorTestValuesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestSkipTest {
    pub base: EhFrameIteratorTest,
}

impl EhFrameIteratorTestSkipTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut iterator = EhFrameIterator::new(
            &raw const (*EH_FRAME_ITERATOR_TEST_SKIP_TEST_TEST_BODY_ENCODED.p())[0],
            (&raw const (*EH_FRAME_ITERATOR_TEST_SKIP_TEST_TEST_BODY_ENCODED.p())[0]).add(size_of::<[u8; 4]>()),
        );
        EhFrameIterator::skip(&raw mut iterator, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"iterator.GetCurrentOffset()".as_ptr(),
                &2,
                &EhFrameIterator::get_current_offset(&raw const iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        35,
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
                c"0xC0".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &0xC0,
                &EhFrameIterator::get_next_byte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        EhFrameIterator::skip(&raw mut iterator, 1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(EhFrameIterator::done(&raw const iterator)),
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
                            __data: c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        38,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.Done()".as_ptr(),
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

pub static EH_FRAME_ITERATOR_TEST_SKIP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_iterator_test_skip_test_test_info() {
    *EH_FRAME_ITERATOR_TEST_SKIP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameIteratorTestSkipTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Skip".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_eh_frame_iterator_test(),
            SuiteApiResolver::<EhFrameIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver::<EhFrameIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                31,
            ),
            UniquePtrEhFrameIteratorTestSkipTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameIteratorTestSkipTest>>(
                    TestFactoryImplVtable::<EhFrameIteratorTestSkipTest>::new_eh_frame_iterator_test_skip_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static EH_FRAME_ITERATOR_TEST_SKIP_TEST_TEST_BODY_ENCODED: rt::Const<[u8; 4]> =
    rt::Const::new([0xDE, 0xAD, 0xC0, 0xDE]);

impl EhFrameIteratorTestSkipTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameIteratorTest::construct(this as *mut EhFrameIteratorTest);
        (*this).base.base.vptr = &raw const EH_FRAME_ITERATOR_TEST_SKIP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameIteratorTest::destroy(this as *mut EhFrameIteratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestSkipTestVtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTestSkipTest),
    pub delete: unsafe fn(*mut EhFrameIteratorTestSkipTest),
    pub set_up: unsafe fn(*mut EhFrameIteratorTestSkipTest),
    pub tear_down: unsafe fn(*mut EhFrameIteratorTestSkipTest),
    pub test_body: unsafe fn(*mut EhFrameIteratorTestSkipTest),
    pub setup: unsafe fn(*mut EhFrameIteratorTestSkipTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_ITERATOR_TEST_SKIP_TEST_VTABLE: rt::Const<(rt::VTable<EhFrameIteratorTestSkipTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EhFrameIteratorTestSkipTestVtable {
            destroy: EhFrameIteratorTestSkipTest::destroy,
            delete: |p0| unsafe {
                EhFrameIteratorTestSkipTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: EhFrameIteratorTestSkipTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestULEB128DecodingTest {
    pub base: EhFrameIteratorTest,
}

impl EhFrameIteratorTestULEB128DecodingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut iterator = EhFrameIterator::new(
            &raw const (*EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_TEST_BODY_ENCODED.p())[0],
            (&raw const (*EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_TEST_BODY_ENCODED.p())[0])
                .add(size_of::<[u8; 3]>()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"624485u".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &624485,
                &EhFrameIterator::get_next_u_leb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(EhFrameIterator::done(&raw const iterator)),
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
                            __data: c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        45,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.Done()".as_ptr(),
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

pub static EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_iterator_test_uleb128_decoding_test_test_info() {
    *EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameIteratorTestULEB128DecodingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ULEB128Decoding".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_eh_frame_iterator_test(),
            SuiteApiResolver::<EhFrameIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<EhFrameIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                41,
            ),
            UniquePtrEhFrameIteratorTestULEB128DecodingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameIteratorTestULEB128DecodingTest>>(TestFactoryImplVtable::<EhFrameIteratorTestULEB128DecodingTest>::new_eh_frame_iterator_test_uleb128_decoding_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_TEST_BODY_ENCODED: rt::Const<[u8; 3]> =
    rt::Const::new([0xE5, 0x8E, 0x26]);

impl EhFrameIteratorTestULEB128DecodingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameIteratorTest::construct(this as *mut EhFrameIteratorTest);
        (*this).base.base.vptr =
            &raw const EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameIteratorTest::destroy(this as *mut EhFrameIteratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestULEB128DecodingTestVtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTestULEB128DecodingTest),
    pub delete: unsafe fn(*mut EhFrameIteratorTestULEB128DecodingTest),
    pub set_up: unsafe fn(*mut EhFrameIteratorTestULEB128DecodingTest),
    pub tear_down: unsafe fn(*mut EhFrameIteratorTestULEB128DecodingTest),
    pub test_body: unsafe fn(*mut EhFrameIteratorTestULEB128DecodingTest),
    pub setup: unsafe fn(*mut EhFrameIteratorTestULEB128DecodingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameIteratorTestULEB128DecodingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameIteratorTestULEB128DecodingTestVtable {
        destroy: EhFrameIteratorTestULEB128DecodingTest::destroy,
        delete: |p0| unsafe {
            EhFrameIteratorTestULEB128DecodingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameIteratorTestULEB128DecodingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestSLEB128DecodingPositiveTest {
    pub base: EhFrameIteratorTest,
}

impl EhFrameIteratorTestSLEB128DecodingPositiveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut iterator = EhFrameIterator::new(
            &raw const (*EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_TEST_BODY_ENCODED.p())[0],
            (&raw const (*EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_TEST_BODY_ENCODED.p())[0])
                .add(size_of::<[u8; 3]>()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"624485".as_ptr(),
                c"iterator.GetNextSLeb128()".as_ptr(),
                &624485,
                &EhFrameIterator::get_next_s_leb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(EhFrameIterator::done(&raw const iterator)),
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
                            __data: c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.Done()".as_ptr(),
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

pub static EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_iterator_test_sleb128_decoding_positive_test_test_info() {
    *EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameIteratorTestSLEB128DecodingPositiveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SLEB128DecodingPositive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_eh_frame_iterator_test(),
            SuiteApiResolver::<EhFrameIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                48,
            ),
            SuiteApiResolver::<EhFrameIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                48,
            ),
            UniquePtrEhFrameIteratorTestSLEB128DecodingPositiveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameIteratorTestSLEB128DecodingPositiveTest>>(TestFactoryImplVtable::<EhFrameIteratorTestSLEB128DecodingPositiveTest>::new_eh_frame_iterator_test_sleb128_decoding_positive_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_TEST_BODY_ENCODED: rt::Const<[u8; 3]> =
    rt::Const::new([0xE5, 0x8E, 0x26]);

impl EhFrameIteratorTestSLEB128DecodingPositiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameIteratorTest::construct(this as *mut EhFrameIteratorTest);
        (*this).base.base.vptr =
            &raw const EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameIteratorTest::destroy(this as *mut EhFrameIteratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestSLEB128DecodingPositiveTestVtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingPositiveTest),
    pub delete: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingPositiveTest),
    pub set_up: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingPositiveTest),
    pub tear_down: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingPositiveTest),
    pub test_body: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingPositiveTest),
    pub setup: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingPositiveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameIteratorTestSLEB128DecodingPositiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameIteratorTestSLEB128DecodingPositiveTestVtable {
        destroy: EhFrameIteratorTestSLEB128DecodingPositiveTest::destroy,
        delete: |p0| unsafe {
            EhFrameIteratorTestSLEB128DecodingPositiveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameIteratorTestSLEB128DecodingPositiveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestSLEB128DecodingNegativeTest {
    pub base: EhFrameIteratorTest,
}

impl EhFrameIteratorTestSLEB128DecodingNegativeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut iterator = EhFrameIterator::new(
            &raw const (*EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_TEST_BODY_ENCODED.p())[0],
            (&raw const (*EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_TEST_BODY_ENCODED.p())[0])
                .add(size_of::<[u8; 3]>()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-624485".as_ptr(),
                c"iterator.GetNextSLeb128()".as_ptr(),
                &-624485,
                &EhFrameIterator::get_next_s_leb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(EhFrameIterator::done(&raw const iterator)),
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
                            __data: c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        59,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.Done()".as_ptr(),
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

pub static EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_iterator_test_sleb128_decoding_negative_test_test_info() {
    *EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameIteratorTestSLEB128DecodingNegativeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SLEB128DecodingNegative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_eh_frame_iterator_test(),
            SuiteApiResolver::<EhFrameIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<EhFrameIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".as_ptr(),
                55,
            ),
            UniquePtrEhFrameIteratorTestSLEB128DecodingNegativeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameIteratorTestSLEB128DecodingNegativeTest>>(TestFactoryImplVtable::<EhFrameIteratorTestSLEB128DecodingNegativeTest>::new_eh_frame_iterator_test_sleb128_decoding_negative_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_TEST_BODY_ENCODED: rt::Const<[u8; 3]> =
    rt::Const::new([0x9B, 0xF1, 0x59]);

impl EhFrameIteratorTestSLEB128DecodingNegativeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameIteratorTest::construct(this as *mut EhFrameIteratorTest);
        (*this).base.base.vptr =
            &raw const EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameIteratorTest::destroy(this as *mut EhFrameIteratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestSLEB128DecodingNegativeTestVtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingNegativeTest),
    pub delete: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingNegativeTest),
    pub set_up: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingNegativeTest),
    pub tear_down: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingNegativeTest),
    pub test_body: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingNegativeTest),
    pub setup: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingNegativeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameIteratorTestSLEB128DecodingNegativeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameIteratorTestSLEB128DecodingNegativeTestVtable {
        destroy: EhFrameIteratorTestSLEB128DecodingNegativeTest::destroy,
        delete: |p0| unsafe {
            EhFrameIteratorTestSLEB128DecodingNegativeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameIteratorTestSLEB128DecodingNegativeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
