// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/ostreams-unittest.cc

use crate::lib::memory::{UniquePtrOstreamAsHexBytesTest, UniquePtrOstreamAsHexTest, allocator, make_unique};
use crate::lib::ostream::basic_ostream;
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::src::utils::ostreams::{AsHex, AsHexBytes, ByteOrder, print_as_hex, print_as_hex_bytes};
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
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OstreamAsHexTest {
    pub base: Test,
}

impl OstreamAsHexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let test_as_hex = OstreamAsHexTestTestBodyClosure { _empty: 0 };
        OstreamAsHexTestTestBodyClosure::call(&raw const test_as_hex, c"0".as_ptr(), &AsHex::new(0, 1, false));
        OstreamAsHexTestTestBodyClosure::call(&raw const test_as_hex, rt::EMPTY.as_ptr(), &AsHex::new(0, 0, false));
        OstreamAsHexTestTestBodyClosure::call(&raw const test_as_hex, c"0x".as_ptr(), &AsHex::new(0, 0, true));
        OstreamAsHexTestTestBodyClosure::call(&raw const test_as_hex, c"0x0".as_ptr(), &AsHex::new(0, 1, true));
        OstreamAsHexTestTestBodyClosure::call(&raw const test_as_hex, c"0x00".as_ptr(), &AsHex::new(0, 2, true));
        OstreamAsHexTestTestBodyClosure::call(&raw const test_as_hex, c"123".as_ptr(), &AsHex::new(0x123, 0, false));
        OstreamAsHexTestTestBodyClosure::call(&raw const test_as_hex, c"0123".as_ptr(), &AsHex::new(0x123, 4, false));
        OstreamAsHexTestTestBodyClosure::call(&raw const test_as_hex, c"0x123".as_ptr(), &AsHex::new(0x123, 0, true));
        OstreamAsHexTestTestBodyClosure::call(&raw const test_as_hex, c"0x123".as_ptr(), &AsHex::new(0x123, 3, true));
        OstreamAsHexTestTestBodyClosure::call(&raw const test_as_hex, c"0x0123".as_ptr(), &AsHex::new(0x123, 4, true));
        OstreamAsHexTestTestBodyClosure::call(
            &raw const test_as_hex,
            c"0x00000123".as_ptr(),
            &AsHex::new(0x123, 8, true),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOstreamAsHexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ostream".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AsHex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                12,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                12,
            ),
            UniquePtrOstreamAsHexTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OstreamAsHexTest>>(TestFactoryImplVtable::<
                    OstreamAsHexTest,
                >::new_ostream_as_hex_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OstreamAsHexTestTestBodyClosure {
    pub _empty: u8,
}

impl OstreamAsHexTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, expected: *const i8, value: *const AsHex) {
        rt::object!(out = basic_ostringstream::construct());
        print_as_hex(out as *mut basic_ostream, value);
        let mut result = rt::room!(basic_string<i8>);
        basic_ostringstream::str(&raw mut result, out);
        let _result = rt::guard(&raw mut result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const i8, basic_string<i8>>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"result".as_ptr(),
                &raw const expected,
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
                        c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                        17,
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
                    assertion_result: AssertionResult::from_bool(eq_str(&raw const result, expected)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_i8_array::<2>(
                        Message::shl_string(
                            Message::shl_i8_array::<7>(
                                Message::shl_i8_const(
                                    Message::shl_i8_array::<12>(t.live(), rt::literal(b"\nexpected: \0")),
                                    expected,
                                ),
                                rt::literal(b"\ngot: \0"),
                            ),
                            &raw const result,
                        ),
                        rt::literal(b"\n\0"),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        18,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result == expected".as_ptr(),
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

impl OstreamAsHexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OSTREAM_AS_HEX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OstreamAsHexTestVtable {
    pub destroy: unsafe fn(*mut OstreamAsHexTest),
    pub delete: unsafe fn(*mut OstreamAsHexTest),
    pub set_up: unsafe fn(*mut OstreamAsHexTest),
    pub tear_down: unsafe fn(*mut OstreamAsHexTest),
    pub test_body: unsafe fn(*mut OstreamAsHexTest),
    pub setup: unsafe fn(*mut OstreamAsHexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OSTREAM_AS_HEX_TEST_VTABLE: rt::Const<(rt::VTable<OstreamAsHexTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OstreamAsHexTestVtable {
            destroy: OstreamAsHexTest::destroy,
            delete: |p0| unsafe {
                OstreamAsHexTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: OstreamAsHexTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OstreamAsHexBytesTest {
    pub base: Test,
}

impl OstreamAsHexBytesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let test_as_hex_bytes = OstreamAsHexBytesTestTestBodyClosure { _empty: 0 };
        // Little endian (default):
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"00".as_ptr(),
            &AsHexBytes::new(0, 1, ByteOrder::LittleEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            rt::EMPTY.as_ptr(),
            &AsHexBytes::new(0, 0, ByteOrder::LittleEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"23 01".as_ptr(),
            &AsHexBytes::new(0x123, 1, ByteOrder::LittleEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"23 01".as_ptr(),
            &AsHexBytes::new(0x123, 1, ByteOrder::LittleEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"23 01".as_ptr(),
            &AsHexBytes::new(0x123, 2, ByteOrder::LittleEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"23 01 00".as_ptr(),
            &AsHexBytes::new(0x123, 3, ByteOrder::LittleEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"ff ff ff ff".as_ptr(),
            &AsHexBytes::new(0xFFFFFFFF, 1, ByteOrder::LittleEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"00 00 00 00".as_ptr(),
            &AsHexBytes::new(0, 4, ByteOrder::LittleEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"56 34 12".as_ptr(),
            &AsHexBytes::new(0x123456, 1, ByteOrder::LittleEndian),
        );
        // Big endian:
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"00".as_ptr(),
            &AsHexBytes::new(0, 1, ByteOrder::BigEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            rt::EMPTY.as_ptr(),
            &AsHexBytes::new(0, 0, ByteOrder::BigEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"01 23".as_ptr(),
            &AsHexBytes::new(0x123, 1, ByteOrder::BigEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"01 23".as_ptr(),
            &AsHexBytes::new(0x123, 1, ByteOrder::BigEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"01 23".as_ptr(),
            &AsHexBytes::new(0x123, 2, ByteOrder::BigEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"00 01 23".as_ptr(),
            &AsHexBytes::new(0x123, 3, ByteOrder::BigEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"ff ff ff ff".as_ptr(),
            &AsHexBytes::new(0xFFFFFFFF, ByteOrder::BigEndian as u8, ByteOrder::LittleEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"00 00 00 00".as_ptr(),
            &AsHexBytes::new(0, 4, ByteOrder::BigEndian),
        );
        OstreamAsHexBytesTestTestBodyClosure::call(
            &raw const test_as_hex_bytes,
            c"12 34 56".as_ptr(),
            &AsHexBytes::new(0x123456, 1, ByteOrder::BigEndian),
        );
    }
}

pub static OSTREAM_AS_HEX_BYTES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ostream_as_hex_bytes_test_test_info() {
    *OSTREAM_AS_HEX_BYTES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOstreamAsHexBytesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ostream".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AsHexBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrOstreamAsHexBytesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OstreamAsHexBytesTest>>(TestFactoryImplVtable::<
                    OstreamAsHexBytesTest,
                >::new_ostream_as_hex_bytes_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OstreamAsHexBytesTestTestBodyClosure {
    pub _empty: u8,
}

impl OstreamAsHexBytesTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, expected: *const i8, value: *const AsHexBytes) {
        rt::object!(out = basic_ostringstream::construct());
        print_as_hex_bytes(out as *mut basic_ostream, value);
        let mut result = rt::room!(basic_string<i8>);
        basic_ostringstream::str(&raw mut result, out);
        let _result = rt::guard(&raw mut result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const i8, basic_string<i8>>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"result".as_ptr(),
                &raw const expected,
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
                        c"../../test/unittests/base/ostreams-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl OstreamAsHexBytesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OSTREAM_AS_HEX_BYTES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OstreamAsHexBytesTestVtable {
    pub destroy: unsafe fn(*mut OstreamAsHexBytesTest),
    pub delete: unsafe fn(*mut OstreamAsHexBytesTest),
    pub set_up: unsafe fn(*mut OstreamAsHexBytesTest),
    pub tear_down: unsafe fn(*mut OstreamAsHexBytesTest),
    pub test_body: unsafe fn(*mut OstreamAsHexBytesTest),
    pub setup: unsafe fn(*mut OstreamAsHexBytesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OSTREAM_AS_HEX_BYTES_TEST_VTABLE: rt::Const<(rt::VTable<OstreamAsHexBytesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OstreamAsHexBytesTestVtable {
            destroy: OstreamAsHexBytesTest::destroy,
            delete: |p0| unsafe {
                OstreamAsHexBytesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: OstreamAsHexBytesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
