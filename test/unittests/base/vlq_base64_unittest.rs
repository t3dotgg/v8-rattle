// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/vlq-base64-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_faea_7faea, make_unique_T_712, unique_ptr_307e, unique_ptr_3e9c, unique_ptr_a34f,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{basic_string, strchr_i8_ptr_i32_64851};
use crate::src::base::vlq_base64::{VLQBase64Decode, charToDigitDecodeForTesting};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64_charToDigit_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64_charToDigit_Test_vtable {
    pub destroy: unsafe fn(*mut VLQBASE64_charToDigit_Test),
    pub delete: unsafe fn(*mut VLQBASE64_charToDigit_Test),
    pub SetUp: unsafe fn(*mut VLQBASE64_charToDigit_Test),
    pub TearDown: unsafe fn(*mut VLQBASE64_charToDigit_Test),
    pub TestBody: unsafe fn(*mut VLQBASE64_charToDigit_Test),
    pub Setup: unsafe fn(*mut VLQBASE64_charToDigit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VLQBASE64_charToDigit_Test_VTABLE: rt::Const<(rt::VTable<VLQBASE64_charToDigit_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQBASE64_charToDigit_Test_vtable {
            destroy: VLQBASE64_charToDigit_Test::dtor,
            delete: |p0| unsafe {
                VLQBASE64_charToDigit_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VLQBASE64_charToDigit_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VLQBASE64_charToDigit_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut kSyms: [i8; 65] =
            const { rt::chars(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/") };
        for i in 0..256i32 {
            let pos = strchr_i8_ptr_i32_64851(&raw mut kSyms as *mut i8, i as i8 as i32);
            let expected =
                if i == 0 || pos.is_null() { -1isize } else { rt::ptr_diff(pos, &raw mut kSyms as *const i8) } as i8;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"charToDigitDecodeForTesting(static_cast<uint8_t>(i))".as_ptr(),
                    &raw const expected,
                    &charToDigitDecodeForTesting(i as u8),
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
                            c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                            22,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VLQBASE64_charToDigit_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VLQBASE64_charToDigit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VLQBASE64_charToDigit_Test_test_info_() {
    *VLQBASE64_charToDigit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_307e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VLQBASE64".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"charToDigit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                15,
            ),
            unique_ptr_307e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VLQBASE64_charToDigit_Test>>(TestFactoryImpl::<
                    VLQBASE64_charToDigit_Test,
                >::internal_new_f0f08(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQBASE64_charToDigit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectedVLQBase64Result {
    pub pos: usize,
    pub result: i32,
}

pub unsafe fn TestVLQBase64Decode(str_: *const i8, expected_results: initializer_list<ExpectedVLQBase64Result>) {
    let mut pos: usize = 0;
    for expect in rt::each(expected_results.begin(), expected_results.end()) {
        let result = VLQBase64Decode(str_, rt::strlen(str_), &raw mut pos);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expect.result".as_ptr(),
                c"result".as_ptr(),
                &raw const (*expect).result,
                &raw const result,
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
                        c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expect.pos".as_ptr(),
                c"pos".as_ptr(),
                &raw const (*expect).pos,
                &raw const pos,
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
                        c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64_DecodeOneSegment_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64_DecodeOneSegment_Test_vtable {
    pub destroy: unsafe fn(*mut VLQBASE64_DecodeOneSegment_Test),
    pub delete: unsafe fn(*mut VLQBASE64_DecodeOneSegment_Test),
    pub SetUp: unsafe fn(*mut VLQBASE64_DecodeOneSegment_Test),
    pub TearDown: unsafe fn(*mut VLQBASE64_DecodeOneSegment_Test),
    pub TestBody: unsafe fn(*mut VLQBASE64_DecodeOneSegment_Test),
    pub Setup: unsafe fn(*mut VLQBASE64_DecodeOneSegment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VLQBASE64_DecodeOneSegment_Test_VTABLE: rt::Const<(rt::VTable<VLQBASE64_DecodeOneSegment_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQBASE64_DecodeOneSegment_Test_vtable {
            destroy: VLQBASE64_DecodeOneSegment_Test::dtor,
            delete: |p0| unsafe {
                VLQBASE64_DecodeOneSegment_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VLQBASE64_DecodeOneSegment_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VLQBASE64_DecodeOneSegment_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TestVLQBase64Decode(
            rt::EMPTY.as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 0, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        // Unsupported symbol.
        TestVLQBase64Decode(
            c"*".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 0, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"&".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 0, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"kt:".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 2, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"k^C".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 1, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        // Imcomplete string.
        TestVLQBase64Decode(
            c"kth4yp".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        // Interpretable strings.
        TestVLQBase64Decode(
            c"A".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 1, result: 0 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"C".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 1, result: 1 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"Y".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 1, result: 12 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"2H".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 2, result: 123 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"ktC".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 3, result: 1234 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"yjY".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 3, result: 12345 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"gkxH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 4, result: 123456 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"uorrC".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 5, result: 1234567 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"80wxX".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 5, result: 12345678 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"qxmvrH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 6, result: 123456789 }]
                    as *const [ExpectedVLQBase64Result; 1] as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"kth4ypC".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 7, result: 1234567890 }]
                    as *const [ExpectedVLQBase64Result; 1] as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"+/////D".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 7, result: i32::MAX }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"D".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 1, result: -1 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"Z".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 1, result: -12 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"3H".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 2, result: -123 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"ltC".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 3, result: -1234 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"zjY".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 3, result: -12345 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"hkxH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 4, result: -123456 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"vorrC".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 5, result: -1234567 }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"90wxX".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 5, result: -12345678 }]
                    as *const [ExpectedVLQBase64Result; 1] as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"rxmvrH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 6, result: -123456789 }]
                    as *const [ExpectedVLQBase64Result; 1] as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"lth4ypC".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 7, result: -1234567890 }]
                    as *const [ExpectedVLQBase64Result; 1] as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        TestVLQBase64Decode(
            c"//////D".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 7, result: -i32::MAX }]
                    as *const [ExpectedVLQBase64Result; 1] as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        // An overflowed value 12345678901 (0x2DFDC1C35).
        TestVLQBase64Decode(
            c"qjuw7/2A".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        // An overflowed value 123456789012(0x1CBE991A14).
        TestVLQBase64Decode(
            c"ohtkz+lH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        // An overflowed value 4294967296  (0x100000000).
        TestVLQBase64Decode(
            c"ggggggE".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        // An overflowed value -12345678901, |value| = (0x2DFDC1C35).
        TestVLQBase64Decode(
            c"rjuw7/2A".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        // An overflowed value -123456789012,|value| = (0x1CBE991A14).
        TestVLQBase64Decode(
            c"phtkz+lH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
        // An overflowed value -4294967296,  |value| = (0x100000000).
        TestVLQBase64Decode(
            c"hgggggE".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[ExpectedVLQBase64Result { pos: 6, result: i32::MIN }] as *const [ExpectedVLQBase64Result; 1]
                    as *const ExpectedVLQBase64Result,
                __size_: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VLQBASE64_DecodeOneSegment_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VLQBASE64_DecodeOneSegment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VLQBASE64_DecodeOneSegment_Test_test_info_() {
    *VLQBASE64_DecodeOneSegment_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_faea_7faea);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VLQBASE64".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DecodeOneSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                42,
            ),
            __Cr_unique_ptr_faea_7faea::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VLQBASE64_DecodeOneSegment_Test>>(TestFactoryImpl::<
                    VLQBASE64_DecodeOneSegment_Test,
                >::internal_new_90652(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQBASE64_DecodeOneSegment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64_DecodeTwoSegment_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64_DecodeTwoSegment_Test_vtable {
    pub destroy: unsafe fn(*mut VLQBASE64_DecodeTwoSegment_Test),
    pub delete: unsafe fn(*mut VLQBASE64_DecodeTwoSegment_Test),
    pub SetUp: unsafe fn(*mut VLQBASE64_DecodeTwoSegment_Test),
    pub TearDown: unsafe fn(*mut VLQBASE64_DecodeTwoSegment_Test),
    pub TestBody: unsafe fn(*mut VLQBASE64_DecodeTwoSegment_Test),
    pub Setup: unsafe fn(*mut VLQBASE64_DecodeTwoSegment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VLQBASE64_DecodeTwoSegment_Test_VTABLE: rt::Const<(rt::VTable<VLQBASE64_DecodeTwoSegment_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQBASE64_DecodeTwoSegment_Test_vtable {
            destroy: VLQBASE64_DecodeTwoSegment_Test::dtor,
            delete: |p0| unsafe {
                VLQBASE64_DecodeTwoSegment_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VLQBASE64_DecodeTwoSegment_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VLQBASE64_DecodeTwoSegment_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TestVLQBase64Decode(
            c"AA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 1, result: 0 },
                    ExpectedVLQBase64Result { pos: 2, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"KA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 1, result: 5 },
                    ExpectedVLQBase64Result { pos: 2, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"AQ".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 1, result: 0 },
                    ExpectedVLQBase64Result { pos: 2, result: 8 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"MG".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 1, result: 6 },
                    ExpectedVLQBase64Result { pos: 2, result: 3 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"a4E".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 1, result: 13 },
                    ExpectedVLQBase64Result { pos: 3, result: 76 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"4GyO".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 2, result: 108 },
                    ExpectedVLQBase64Result { pos: 4, result: 233 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"ggEqnD".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 3, result: 2048 },
                    ExpectedVLQBase64Result { pos: 6, result: 1653 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"g2/D0ilF".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 4, result: 65376 },
                    ExpectedVLQBase64Result { pos: 8, result: 84522 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"ss6gBy0m3B".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 5, result: 537798 },
                    ExpectedVLQBase64Result { pos: 10, result: 904521 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"LA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 1, result: -5 },
                    ExpectedVLQBase64Result { pos: 2, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"AR".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 1, result: 0 },
                    ExpectedVLQBase64Result { pos: 2, result: -8 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"NH".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 1, result: -6 },
                    ExpectedVLQBase64Result { pos: 2, result: -3 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"b5E".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 1, result: -13 },
                    ExpectedVLQBase64Result { pos: 3, result: -76 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"5GzO".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 2, result: -108 },
                    ExpectedVLQBase64Result { pos: 4, result: -233 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"hgErnD".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 3, result: -2048 },
                    ExpectedVLQBase64Result { pos: 6, result: -1653 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"h2/D1ilF".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 4, result: -65376 },
                    ExpectedVLQBase64Result { pos: 8, result: -84522 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"ts6gBz0m3B".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 5, result: -537798 },
                    ExpectedVLQBase64Result { pos: 10, result: -904521 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"4GzO".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 2, result: 108 },
                    ExpectedVLQBase64Result { pos: 4, result: -233 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"ggErnD".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 3, result: 2048 },
                    ExpectedVLQBase64Result { pos: 6, result: -1653 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"g2/D1ilF".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 4, result: 65376 },
                    ExpectedVLQBase64Result { pos: 8, result: -84522 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"ss6gBz0m3B".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 5, result: 537798 },
                    ExpectedVLQBase64Result { pos: 10, result: -904521 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"5GyO".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 2, result: -108 },
                    ExpectedVLQBase64Result { pos: 4, result: 233 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"hgEqnD".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 3, result: -2048 },
                    ExpectedVLQBase64Result { pos: 6, result: 1653 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"h2/D0ilF".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 4, result: -65376 },
                    ExpectedVLQBase64Result { pos: 8, result: 84522 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
        TestVLQBase64Decode(
            c"ts6gBy0m3B".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 5, result: -537798 },
                    ExpectedVLQBase64Result { pos: 10, result: 904521 },
                ] as *const [ExpectedVLQBase64Result; 2] as *const ExpectedVLQBase64Result,
                __size_: 2,
            },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VLQBASE64_DecodeTwoSegment_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VLQBASE64_DecodeTwoSegment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VLQBASE64_DecodeTwoSegment_Test_test_info_() {
    *VLQBASE64_DecodeTwoSegment_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a34f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VLQBASE64".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DecodeTwoSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                98,
            ),
            unique_ptr_a34f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VLQBASE64_DecodeTwoSegment_Test>>(TestFactoryImpl::<
                    VLQBASE64_DecodeTwoSegment_Test,
                >::internal_new_62fba(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQBASE64_DecodeTwoSegment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64_DecodeFourSegment_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQBASE64_DecodeFourSegment_Test_vtable {
    pub destroy: unsafe fn(*mut VLQBASE64_DecodeFourSegment_Test),
    pub delete: unsafe fn(*mut VLQBASE64_DecodeFourSegment_Test),
    pub SetUp: unsafe fn(*mut VLQBASE64_DecodeFourSegment_Test),
    pub TearDown: unsafe fn(*mut VLQBASE64_DecodeFourSegment_Test),
    pub TestBody: unsafe fn(*mut VLQBASE64_DecodeFourSegment_Test),
    pub Setup: unsafe fn(*mut VLQBASE64_DecodeFourSegment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VLQBASE64_DecodeFourSegment_Test_VTABLE: rt::Const<(rt::VTable<VLQBASE64_DecodeFourSegment_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQBASE64_DecodeFourSegment_Test_vtable {
            destroy: VLQBASE64_DecodeFourSegment_Test::dtor,
            delete: |p0| unsafe {
                VLQBASE64_DecodeFourSegment_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VLQBASE64_DecodeFourSegment_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VLQBASE64_DecodeFourSegment_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TestVLQBase64Decode(
            c"AAAA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 1, result: 0 },
                    ExpectedVLQBase64Result { pos: 2, result: 0 },
                    ExpectedVLQBase64Result { pos: 3, result: 0 },
                    ExpectedVLQBase64Result { pos: 4, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size_: 4,
            },
        );
        TestVLQBase64Decode(
            c"QADA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 1, result: 8 },
                    ExpectedVLQBase64Result { pos: 2, result: 0 },
                    ExpectedVLQBase64Result { pos: 3, result: -1 },
                    ExpectedVLQBase64Result { pos: 4, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size_: 4,
            },
        );
        TestVLQBase64Decode(
            c"ECQY".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 1, result: 2 },
                    ExpectedVLQBase64Result { pos: 2, result: 1 },
                    ExpectedVLQBase64Result { pos: 3, result: 8 },
                    ExpectedVLQBase64Result { pos: 4, result: 12 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size_: 4,
            },
        );
        TestVLQBase64Decode(
            c"goGguCioPk9I".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 3, result: 3200 },
                    ExpectedVLQBase64Result { pos: 6, result: 1248 },
                    ExpectedVLQBase64Result { pos: 9, result: 7809 },
                    ExpectedVLQBase64Result { pos: 12, result: 4562 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size_: 4,
            },
        );
        TestVLQBase64Decode(
            c"6/BACA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 3, result: 1021 },
                    ExpectedVLQBase64Result { pos: 4, result: 0 },
                    ExpectedVLQBase64Result { pos: 5, result: 1 },
                    ExpectedVLQBase64Result { pos: 6, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size_: 4,
            },
        );
        TestVLQBase64Decode(
            c"urCAQA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 3, result: 1207 },
                    ExpectedVLQBase64Result { pos: 4, result: 0 },
                    ExpectedVLQBase64Result { pos: 5, result: 8 },
                    ExpectedVLQBase64Result { pos: 6, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size_: 4,
            },
        );
        TestVLQBase64Decode(
            c"sDACA".as_ptr(),
            initializer_list::<ExpectedVLQBase64Result> {
                __begin_: &[
                    ExpectedVLQBase64Result { pos: 2, result: 54 },
                    ExpectedVLQBase64Result { pos: 3, result: 0 },
                    ExpectedVLQBase64Result { pos: 4, result: 1 },
                    ExpectedVLQBase64Result { pos: 5, result: 0 },
                ] as *const [ExpectedVLQBase64Result; 4] as *const ExpectedVLQBase64Result,
                __size_: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VLQBASE64_DecodeFourSegment_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VLQBASE64_DecodeFourSegment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VLQBASE64_DecodeFourSegment_Test_test_info_() {
    *VLQBASE64_DecodeFourSegment_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e9c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VLQBASE64".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DecodeFourSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/vlq-base64-unittest.cc".as_ptr(),
                126,
            ),
            unique_ptr_3e9c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VLQBASE64_DecodeFourSegment_Test>>(TestFactoryImpl::<
                    VLQBASE64_DecodeFourSegment_Test,
                >::internal_new_799df(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQBASE64_DecodeFourSegment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
