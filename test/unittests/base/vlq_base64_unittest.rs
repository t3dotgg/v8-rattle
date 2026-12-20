// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/vlq-base64-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrVLQBASE64CharToDigitTest, UniquePtrVLQBASE64DecodeFourSegmentTest, UniquePtrVLQBASE64DecodeOneSegmentTest,
    UniquePtrVLQBASE64DecodeTwoSegmentTest, allocator, make_unique,
};
use crate::lib::string::{basic_string, strchr};
use crate::src::base::vlq_base64::{char_to_digit_decode_for_testing, vlq_base64_decode};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64CharToDigitTest {
    pub base: Test,
}

impl VLQBASE64CharToDigitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut syms: [i8; 65] =
            const { rt::chars(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/") };
        for i in 0..256i32 {
            let pos = strchr(&raw mut syms as *mut i8, i as i8 as i32);
            let expected =
                if i == 0 || pos.is_null() { -1isize } else { rt::ptr_diff(pos, &raw mut syms as *const i8) } as i8;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_i8(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"charToDigitDecodeForTesting(static_cast<uint8_t>(i))".as_ptr(),
                    &raw const expected,
                    &char_to_digit_decode_for_testing(i as u8),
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
                            c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                            22,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrVLQBASE64CharToDigitTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"VLQBASE64".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"charToDigit".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        15,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                    15,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                    15,
                ),
                UniquePtrVLQBASE64CharToDigitTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<VLQBASE64CharToDigitTest>>(
                        TestFactoryImplVtable::<VLQBASE64CharToDigitTest>::new_vlqbase64_char_to_digit_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl VLQBASE64CharToDigitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VLQBASE64_CHAR_TO_DIGIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64CharToDigitTestVtable {
    pub destroy: unsafe fn(*mut VLQBASE64CharToDigitTest),
    pub delete: unsafe fn(*mut VLQBASE64CharToDigitTest),
    pub set_up: unsafe fn(*mut VLQBASE64CharToDigitTest),
    pub tear_down: unsafe fn(*mut VLQBASE64CharToDigitTest),
    pub test_body: unsafe fn(*mut VLQBASE64CharToDigitTest),
    pub setup: unsafe fn(*mut VLQBASE64CharToDigitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VLQBASE64_CHAR_TO_DIGIT_TEST_VTABLE: rt::Const<(rt::VTable<VLQBASE64CharToDigitTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQBASE64CharToDigitTestVtable {
            destroy: VLQBASE64CharToDigitTest::destroy,
            delete: |p0| unsafe {
                VLQBASE64CharToDigitTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: VLQBASE64CharToDigitTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectedVLQBase64Result {
    pub pos: usize,
    pub result: i32,
}

pub unsafe fn test_vlq_base64_decode(str_: *const i8, expected_results: initializer_list<ExpectedVLQBase64Result>) {
    let mut pos: usize = 0;
    for expect in rt::each(expected_results.begin(), expected_results.end()) {
        let result = vlq_base64_decode(str_, rt::strlen(str_), &raw mut pos);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expect.result".as_ptr(),
                c"result".as_ptr(),
                &raw const (*expect).result,
                &raw const result,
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
                        c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expect.pos".as_ptr(),
                c"pos".as_ptr(),
                &raw const (*expect).pos,
                &raw const pos,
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
                        c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64DecodeOneSegmentTest {
    pub base: Test,
}

impl VLQBASE64DecodeOneSegmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_vlq_base64_decode(
            rt::EMPTY.as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 0, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        // Unsupported symbol.
        test_vlq_base64_decode(
            c"*".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 0, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"&".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 0, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"kt:".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 2, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"k^C".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 1, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        // Imcomplete string.
        test_vlq_base64_decode(
            c"kth4yp".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        // Interpretable strings.
        test_vlq_base64_decode(
            c"A".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 1, result: 0 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"C".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 1, result: 1 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"Y".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 1, result: 12 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"2H".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 2, result: 123 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"ktC".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 3, result: 1234 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"yjY".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 3, result: 12345 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"gkxH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 4, result: 123456 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"uorrC".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 5, result: 1234567 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"80wxX".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 5, result: 12345678 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"qxmvrH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 6, result: 123456789 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"kth4ypC".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 7, result: 1234567890 }]
                    as *const [ExpectedVLQBase64Result; 1] as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"+/////D".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 7, result: i32::MAX }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"D".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 1, result: -1 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"Z".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 1, result: -12 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"3H".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 2, result: -123 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"ltC".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 3, result: -1234 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"zjY".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 3, result: -12345 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"hkxH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 4, result: -123456 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"vorrC".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 5, result: -1234567 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"90wxX".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 5, result: -12345678 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"rxmvrH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 6, result: -123456789 }]
                    as *const [ExpectedVLQBase64Result; 1] as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"lth4ypC".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 7, result: -1234567890 }]
                    as *const [ExpectedVLQBase64Result; 1] as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        test_vlq_base64_decode(
            c"//////D".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 7, result: -i32::MAX }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        // An overflowed value 12345678901 (0x2DFDC1C35).
        test_vlq_base64_decode(
            c"qjuw7/2A".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        // An overflowed value 123456789012(0x1CBE991A14).
        test_vlq_base64_decode(
            c"ohtkz+lH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        // An overflowed value 4294967296  (0x100000000).
        test_vlq_base64_decode(
            c"ggggggE".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        // An overflowed value -12345678901, |value| = (0x2DFDC1C35).
        test_vlq_base64_decode(
            c"rjuw7/2A".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        // An overflowed value -123456789012,|value| = (0x1CBE991A14).
        test_vlq_base64_decode(
            c"phtkz+lH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
        // An overflowed value -4294967296,  |value| = (0x100000000).
        test_vlq_base64_decode(
            c"hgggggE".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size: 1,
            },
        );
    }
}

pub static VLQBASE64_DECODE_ONE_SEGMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_vlqbase64_decode_one_segment_test_test_info() {
    *VLQBASE64_DECODE_ONE_SEGMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVLQBASE64DecodeOneSegmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VLQBASE64".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DecodeOneSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                42,
            ),
            UniquePtrVLQBASE64DecodeOneSegmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VLQBASE64DecodeOneSegmentTest>>(
                    TestFactoryImplVtable::<VLQBASE64DecodeOneSegmentTest>::new_vlqbase64_decode_one_segment_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQBASE64DecodeOneSegmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VLQBASE64_DECODE_ONE_SEGMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64DecodeOneSegmentTestVtable {
    pub destroy: unsafe fn(*mut VLQBASE64DecodeOneSegmentTest),
    pub delete: unsafe fn(*mut VLQBASE64DecodeOneSegmentTest),
    pub set_up: unsafe fn(*mut VLQBASE64DecodeOneSegmentTest),
    pub tear_down: unsafe fn(*mut VLQBASE64DecodeOneSegmentTest),
    pub test_body: unsafe fn(*mut VLQBASE64DecodeOneSegmentTest),
    pub setup: unsafe fn(*mut VLQBASE64DecodeOneSegmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VLQBASE64_DECODE_ONE_SEGMENT_TEST_VTABLE: rt::Const<(rt::VTable<VLQBASE64DecodeOneSegmentTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQBASE64DecodeOneSegmentTestVtable {
            destroy: VLQBASE64DecodeOneSegmentTest::destroy,
            delete: |p0| unsafe {
                VLQBASE64DecodeOneSegmentTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: VLQBASE64DecodeOneSegmentTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64DecodeTwoSegmentTest {
    pub base: Test,
}

impl VLQBASE64DecodeTwoSegmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_vlq_base64_decode(
            c"AA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 1, result: 0 }, ExpectedVLQBase64Result { pos: 2, result: 0 }]
                    as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"KA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 1, result: 5 }, ExpectedVLQBase64Result { pos: 2, result: 0 }]
                    as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"AQ".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 1, result: 0 }, ExpectedVLQBase64Result { pos: 2, result: 8 }]
                    as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"MG".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[ExpectedVLQBase64Result { pos: 1, result: 6 }, ExpectedVLQBase64Result { pos: 2, result: 3 }]
                    as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"a4E".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 1, result: 13 },
                    ExpectedVLQBase64Result { pos: 3, result: 76 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"4GyO".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 2, result: 108 },
                    ExpectedVLQBase64Result { pos: 4, result: 233 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"ggEqnD".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 3, result: 2048 },
                    ExpectedVLQBase64Result { pos: 6, result: 1653 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"g2/D0ilF".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 4, result: 65376 },
                    ExpectedVLQBase64Result { pos: 8, result: 84522 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"ss6gBy0m3B".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 5, result: 537798 },
                    ExpectedVLQBase64Result { pos: 10, result: 904521 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"LA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 1, result: -5 },
                    ExpectedVLQBase64Result { pos: 2, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"AR".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 1, result: 0 },
                    ExpectedVLQBase64Result { pos: 2, result: -8 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"NH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 1, result: -6 },
                    ExpectedVLQBase64Result { pos: 2, result: -3 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"b5E".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 1, result: -13 },
                    ExpectedVLQBase64Result { pos: 3, result: -76 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"5GzO".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 2, result: -108 },
                    ExpectedVLQBase64Result { pos: 4, result: -233 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"hgErnD".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 3, result: -2048 },
                    ExpectedVLQBase64Result { pos: 6, result: -1653 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"h2/D1ilF".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 4, result: -65376 },
                    ExpectedVLQBase64Result { pos: 8, result: -84522 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"ts6gBz0m3B".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 5, result: -537798 },
                    ExpectedVLQBase64Result { pos: 10, result: -904521 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"4GzO".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 2, result: 108 },
                    ExpectedVLQBase64Result { pos: 4, result: -233 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"ggErnD".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 3, result: 2048 },
                    ExpectedVLQBase64Result { pos: 6, result: -1653 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"g2/D1ilF".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 4, result: 65376 },
                    ExpectedVLQBase64Result { pos: 8, result: -84522 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"ss6gBz0m3B".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 5, result: 537798 },
                    ExpectedVLQBase64Result { pos: 10, result: -904521 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"5GyO".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 2, result: -108 },
                    ExpectedVLQBase64Result { pos: 4, result: 233 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"hgEqnD".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 3, result: -2048 },
                    ExpectedVLQBase64Result { pos: 6, result: 1653 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"h2/D0ilF".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 4, result: -65376 },
                    ExpectedVLQBase64Result { pos: 8, result: 84522 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
        test_vlq_base64_decode(
            c"ts6gBy0m3B".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 5, result: -537798 },
                    ExpectedVLQBase64Result { pos: 10, result: 904521 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size: 2,
            },
        );
    }
}

pub static VLQBASE64_DECODE_TWO_SEGMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_vlqbase64_decode_two_segment_test_test_info() {
    *VLQBASE64_DECODE_TWO_SEGMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVLQBASE64DecodeTwoSegmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VLQBASE64".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DecodeTwoSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                98,
            ),
            UniquePtrVLQBASE64DecodeTwoSegmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VLQBASE64DecodeTwoSegmentTest>>(
                    TestFactoryImplVtable::<VLQBASE64DecodeTwoSegmentTest>::new_vlqbase64_decode_two_segment_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQBASE64DecodeTwoSegmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VLQBASE64_DECODE_TWO_SEGMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64DecodeTwoSegmentTestVtable {
    pub destroy: unsafe fn(*mut VLQBASE64DecodeTwoSegmentTest),
    pub delete: unsafe fn(*mut VLQBASE64DecodeTwoSegmentTest),
    pub set_up: unsafe fn(*mut VLQBASE64DecodeTwoSegmentTest),
    pub tear_down: unsafe fn(*mut VLQBASE64DecodeTwoSegmentTest),
    pub test_body: unsafe fn(*mut VLQBASE64DecodeTwoSegmentTest),
    pub setup: unsafe fn(*mut VLQBASE64DecodeTwoSegmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VLQBASE64_DECODE_TWO_SEGMENT_TEST_VTABLE: rt::Const<(rt::VTable<VLQBASE64DecodeTwoSegmentTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQBASE64DecodeTwoSegmentTestVtable {
            destroy: VLQBASE64DecodeTwoSegmentTest::destroy,
            delete: |p0| unsafe {
                VLQBASE64DecodeTwoSegmentTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: VLQBASE64DecodeTwoSegmentTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64DecodeFourSegmentTest {
    pub base: Test,
}

impl VLQBASE64DecodeFourSegmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_vlq_base64_decode(
            c"AAAA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 1, result: 0 },
                    ExpectedVLQBase64Result { pos: 2, result: 0 },
                    ExpectedVLQBase64Result { pos: 3, result: 0 },
                    ExpectedVLQBase64Result { pos: 4, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size: 4,
            },
        );
        test_vlq_base64_decode(
            c"QADA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 1, result: 8 },
                    ExpectedVLQBase64Result { pos: 2, result: 0 },
                    ExpectedVLQBase64Result { pos: 3, result: -1 },
                    ExpectedVLQBase64Result { pos: 4, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size: 4,
            },
        );
        test_vlq_base64_decode(
            c"ECQY".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 1, result: 2 },
                    ExpectedVLQBase64Result { pos: 2, result: 1 },
                    ExpectedVLQBase64Result { pos: 3, result: 8 },
                    ExpectedVLQBase64Result { pos: 4, result: 12 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size: 4,
            },
        );
        test_vlq_base64_decode(
            c"goGguCioPk9I".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 3, result: 3200 },
                    ExpectedVLQBase64Result { pos: 6, result: 1248 },
                    ExpectedVLQBase64Result { pos: 9, result: 7809 },
                    ExpectedVLQBase64Result { pos: 12, result: 4562 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size: 4,
            },
        );
        test_vlq_base64_decode(
            c"6/BACA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 3, result: 1021 },
                    ExpectedVLQBase64Result { pos: 4, result: 0 },
                    ExpectedVLQBase64Result { pos: 5, result: 1 },
                    ExpectedVLQBase64Result { pos: 6, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size: 4,
            },
        );
        test_vlq_base64_decode(
            c"urCAQA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 3, result: 1207 },
                    ExpectedVLQBase64Result { pos: 4, result: 0 },
                    ExpectedVLQBase64Result { pos: 5, result: 8 },
                    ExpectedVLQBase64Result { pos: 6, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size: 4,
            },
        );
        test_vlq_base64_decode(
            c"sDACA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin: &[
                    ExpectedVLQBase64Result { pos: 2, result: 54 },
                    ExpectedVLQBase64Result { pos: 3, result: 0 },
                    ExpectedVLQBase64Result { pos: 4, result: 1 },
                    ExpectedVLQBase64Result { pos: 5, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size: 4,
            },
        );
    }
}

pub static VLQBASE64_DECODE_FOUR_SEGMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_vlqbase64_decode_four_segment_test_test_info() {
    *VLQBASE64_DECODE_FOUR_SEGMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVLQBASE64DecodeFourSegmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VLQBASE64".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DecodeFourSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                126,
            ),
            UniquePtrVLQBASE64DecodeFourSegmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VLQBASE64DecodeFourSegmentTest>>(
                    TestFactoryImplVtable::<VLQBASE64DecodeFourSegmentTest>::new_vlqbase64_decode_four_segment_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQBASE64DecodeFourSegmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VLQBASE64_DECODE_FOUR_SEGMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64DecodeFourSegmentTestVtable {
    pub destroy: unsafe fn(*mut VLQBASE64DecodeFourSegmentTest),
    pub delete: unsafe fn(*mut VLQBASE64DecodeFourSegmentTest),
    pub set_up: unsafe fn(*mut VLQBASE64DecodeFourSegmentTest),
    pub tear_down: unsafe fn(*mut VLQBASE64DecodeFourSegmentTest),
    pub test_body: unsafe fn(*mut VLQBASE64DecodeFourSegmentTest),
    pub setup: unsafe fn(*mut VLQBASE64DecodeFourSegmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VLQBASE64_DECODE_FOUR_SEGMENT_TEST_VTABLE: rt::Const<(rt::VTable<VLQBASE64DecodeFourSegmentTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQBASE64DecodeFourSegmentTestVtable {
            destroy: VLQBASE64DecodeFourSegmentTest::destroy,
            delete: |p0| unsafe {
                VLQBASE64DecodeFourSegmentTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: VLQBASE64DecodeFourSegmentTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
