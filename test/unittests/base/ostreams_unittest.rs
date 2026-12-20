// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/ostreams-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_4cfc, unique_ptr_93bd};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::sstream::ostringstream;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::basic_string_view;
use crate::src::utils::ostreams::{AsHex, AsHexBytes, op_shl, op_shl_AsHexBytes_ref};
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ostream_AsHex_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ostream_AsHex_Test_vtable {
    pub destroy: unsafe fn(*mut Ostream_AsHex_Test),
    pub delete: unsafe fn(*mut Ostream_AsHex_Test),
    pub SetUp: unsafe fn(*mut Ostream_AsHex_Test),
    pub TearDown: unsafe fn(*mut Ostream_AsHex_Test),
    pub TestBody: unsafe fn(*mut Ostream_AsHex_Test),
    pub Setup: unsafe fn(*mut Ostream_AsHex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Ostream_AsHex_Test_VTABLE: rt::Const<(rt::VTable<Ostream_AsHex_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Ostream_AsHex_Test_vtable {
            destroy: Ostream_AsHex_Test::dtor,
            delete: |p0| unsafe {
                Ostream_AsHex_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Ostream_AsHex_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Ostream_AsHex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Ostream_AsHex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let testAsHex = Ostream_AsHex_Test_TestBody_Lambda { _empty: 0 };
        Ostream_AsHex_Test_TestBody_Lambda::call(&raw const testAsHex, c"0".as_ptr(), &AsHex::new(0, 1, false));
        Ostream_AsHex_Test_TestBody_Lambda::call(&raw const testAsHex, rt::EMPTY.as_ptr(), &AsHex::new(0, 0, false));
        Ostream_AsHex_Test_TestBody_Lambda::call(&raw const testAsHex, c"0x".as_ptr(), &AsHex::new(0, 0, true));
        Ostream_AsHex_Test_TestBody_Lambda::call(&raw const testAsHex, c"0x0".as_ptr(), &AsHex::new(0, 1, true));
        Ostream_AsHex_Test_TestBody_Lambda::call(&raw const testAsHex, c"0x00".as_ptr(), &AsHex::new(0, 2, true));
        Ostream_AsHex_Test_TestBody_Lambda::call(&raw const testAsHex, c"123".as_ptr(), &AsHex::new(0x123, 0, false));
        Ostream_AsHex_Test_TestBody_Lambda::call(&raw const testAsHex, c"0123".as_ptr(), &AsHex::new(0x123, 4, false));
        Ostream_AsHex_Test_TestBody_Lambda::call(&raw const testAsHex, c"0x123".as_ptr(), &AsHex::new(0x123, 0, true));
        Ostream_AsHex_Test_TestBody_Lambda::call(&raw const testAsHex, c"0x123".as_ptr(), &AsHex::new(0x123, 3, true));
        Ostream_AsHex_Test_TestBody_Lambda::call(&raw const testAsHex, c"0x0123".as_ptr(), &AsHex::new(0x123, 4, true));
        Ostream_AsHex_Test_TestBody_Lambda::call(
            &raw const testAsHex,
            c"0x00000123".as_ptr(),
            &AsHex::new(0x123, 8, true),
        );
    }
}

pub static Ostream_AsHex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Ostream_AsHex_Test_test_info_() {
    *Ostream_AsHex_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4cfc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Ostream".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsHex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    12,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                12,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                12,
            ),
            unique_ptr_4cfc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Ostream_AsHex_Test>>(TestFactoryImpl::<
                    Ostream_AsHex_Test,
                >::internal_new_7caa7(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ostream_AsHex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ostream_AsHex_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl Ostream_AsHex_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, expected: *const i8, value: *const AsHex) {
        rt::local!(out, ostringstream);
        ostringstream::ctor(out);
        let _out = rt::guard(out);
        op_shl(out as *mut ostream, value);
        let mut result = rt::room!(basic_string<i8>);
        ostringstream::str__const(&raw mut result, out);
        let _result = rt::guard(&raw mut result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_i8_ptr_string(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"result".as_ptr(),
                &raw const expected,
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
                        c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_i8_char_traits_i8_allocator_i8(
                    &raw const result,
                    expected,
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
                    let a_5 = Message::op_shl_i8_array_ref::<2>(
                        Message::op_shl_string(
                            Message::op_shl_i8_array_ref::<7>(
                                Message::op_shl_const_i8(
                                    Message::op_shl_i8_array_ref::<12>(
                                        t_4.live(),
                                        c"\nexpected: ".as_ptr() as *const [i8; 12],
                                    ),
                                    expected,
                                ),
                                c"\ngot: ".as_ptr() as *const [i8; 7],
                            ),
                            &raw const result,
                        ),
                        c"\n".as_ptr() as *const [i8; 2],
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        18,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result == expected".as_ptr(),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ostream_AsHexBytes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ostream_AsHexBytes_Test_vtable {
    pub destroy: unsafe fn(*mut Ostream_AsHexBytes_Test),
    pub delete: unsafe fn(*mut Ostream_AsHexBytes_Test),
    pub SetUp: unsafe fn(*mut Ostream_AsHexBytes_Test),
    pub TearDown: unsafe fn(*mut Ostream_AsHexBytes_Test),
    pub TestBody: unsafe fn(*mut Ostream_AsHexBytes_Test),
    pub Setup: unsafe fn(*mut Ostream_AsHexBytes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Ostream_AsHexBytes_Test_VTABLE: rt::Const<(rt::VTable<Ostream_AsHexBytes_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Ostream_AsHexBytes_Test_vtable {
            destroy: Ostream_AsHexBytes_Test::dtor,
            delete: |p0| unsafe {
                Ostream_AsHexBytes_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Ostream_AsHexBytes_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Ostream_AsHexBytes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Ostream_AsHexBytes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let testAsHexBytes = Ostream_AsHexBytes_Test_TestBody_Lambda { _empty: 0 };
        // Little endian (default):
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"00".as_ptr(),
            &AsHexBytes::new(0, 1, AsHexBytes::kLittleEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            rt::EMPTY.as_ptr(),
            &AsHexBytes::new(0, 0, AsHexBytes::kLittleEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"23 01".as_ptr(),
            &AsHexBytes::new(0x123, 1, AsHexBytes::kLittleEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"23 01".as_ptr(),
            &AsHexBytes::new(0x123, 1, AsHexBytes::kLittleEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"23 01".as_ptr(),
            &AsHexBytes::new(0x123, 2, AsHexBytes::kLittleEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"23 01 00".as_ptr(),
            &AsHexBytes::new(0x123, 3, AsHexBytes::kLittleEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"ff ff ff ff".as_ptr(),
            &AsHexBytes::new(0xFFFFFFFF, 1, AsHexBytes::kLittleEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"00 00 00 00".as_ptr(),
            &AsHexBytes::new(0, 4, AsHexBytes::kLittleEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"56 34 12".as_ptr(),
            &AsHexBytes::new(0x123456, 1, AsHexBytes::kLittleEndian),
        );
        // Big endian:
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"00".as_ptr(),
            &AsHexBytes::new(0, 1, AsHexBytes::kBigEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            rt::EMPTY.as_ptr(),
            &AsHexBytes::new(0, 0, AsHexBytes::kBigEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"01 23".as_ptr(),
            &AsHexBytes::new(0x123, 1, AsHexBytes::kBigEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"01 23".as_ptr(),
            &AsHexBytes::new(0x123, 1, AsHexBytes::kBigEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"01 23".as_ptr(),
            &AsHexBytes::new(0x123, 2, AsHexBytes::kBigEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"00 01 23".as_ptr(),
            &AsHexBytes::new(0x123, 3, AsHexBytes::kBigEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"ff ff ff ff".as_ptr(),
            &AsHexBytes::new(0xFFFFFFFF, AsHexBytes::kBigEndian as u8, AsHexBytes::kLittleEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"00 00 00 00".as_ptr(),
            &AsHexBytes::new(0, 4, AsHexBytes::kBigEndian),
        );
        Ostream_AsHexBytes_Test_TestBody_Lambda::call(
            &raw const testAsHexBytes,
            c"12 34 56".as_ptr(),
            &AsHexBytes::new(0x123456, 1, AsHexBytes::kBigEndian),
        );
    }
}

pub static Ostream_AsHexBytes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Ostream_AsHexBytes_Test_test_info_() {
    *Ostream_AsHexBytes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_93bd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Ostream".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsHexBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_93bd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Ostream_AsHexBytes_Test>>(TestFactoryImpl::<
                    Ostream_AsHexBytes_Test,
                >::internal_new_22130(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ostream_AsHexBytes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ostream_AsHexBytes_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl Ostream_AsHexBytes_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, expected: *const i8, value: *const AsHexBytes) {
        rt::local!(out, ostringstream);
        ostringstream::ctor(out);
        let _out = rt::guard(out);
        op_shl_AsHexBytes_ref(out as *mut ostream, value);
        let mut result = rt::room!(basic_string<i8>);
        ostringstream::str__const(&raw mut result, out);
        let _result = rt::guard(&raw mut result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_i8_ptr_string(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"result".as_ptr(),
                &raw const expected,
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
                        c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}
