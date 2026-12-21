// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/ostreams-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrOstreamAsHexBytesTest, UniquePtrOstreamAsHexTest, allocator, make_unique};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::string_view;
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
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OstreamAsHexTest {
    pub base: Test,
}

rt::derives!(OstreamAsHexTest, base: Test);

impl OstreamAsHexTest {
    pub unsafe fn test_body(&self) {
        let test_as_hex = |expected: Ptr<i8>, value: Ptr<AsHex>| {
            rt::object!(out = ostringstream::construct());
            print_as_hex(out.cast(), value);
            rt::object!(string, mut result = out.str());
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i8>, string, ()>(c"expected".p(), c"result".p(), expected.p(), result.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/ostreams-unittest.cc".p(),
                            17,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_str(result.p(), expected)),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<12>(Ptr::new(rt::literal(b"\nexpected: \0")))
                    .shl_4(expected)
                    .shl_i8_array::<7>(Ptr::new(rt::literal(b"\ngot: \0")))
                    .shl_string(result.p())
                    .shl_i8_array::<2>(Ptr::new(rt::literal(b"\n\0")));
                let a_2 = string_view::of(c"../../test/unittests/base/ostreams-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"result == expected".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        18,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        };
        test_as_hex(c"0".p(), Ptr::to(&mut AsHex::new(0, 1, false)));
        test_as_hex(Ptr::new(rt::EMPTY.as_ptr()), Ptr::to(&mut AsHex::new(0, 0, false)));
        test_as_hex(c"0x".p(), Ptr::to(&mut AsHex::new(0, 0, true)));
        test_as_hex(c"0x0".p(), Ptr::to(&mut AsHex::new(0, 1, true)));
        test_as_hex(c"0x00".p(), Ptr::to(&mut AsHex::new(0, 2, true)));
        test_as_hex(c"123".p(), Ptr::to(&mut AsHex::new(0x123, 0, false)));
        test_as_hex(c"0123".p(), Ptr::to(&mut AsHex::new(0x123, 4, false)));
        test_as_hex(c"0x123".p(), Ptr::to(&mut AsHex::new(0x123, 0, true)));
        test_as_hex(c"0x123".p(), Ptr::to(&mut AsHex::new(0x123, 3, true)));
        test_as_hex(c"0x0123".p(), Ptr::to(&mut AsHex::new(0x123, 4, true)));
        test_as_hex(c"0x00000123".p(), Ptr::to(&mut AsHex::new(0x123, 8, true)));
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ostream".p(), rt::zeroed!(allocator<i8>))).0),
            c"AsHex".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ostreams-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    12,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ostreams-unittest.cc".p(),
                12,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ostreams-unittest.cc".p(),
                12,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrOstreamAsHexTest>(
                    TestFactoryImpl::<OstreamAsHexTest>::new_ostream_as_hex_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl OstreamAsHexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OSTREAM_AS_HEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: OstreamAsHexTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OstreamAsHexBytesTest {
    pub base: Test,
}

rt::derives!(OstreamAsHexBytesTest, base: Test);

impl OstreamAsHexBytesTest {
    pub unsafe fn test_body(&self) {
        let test_as_hex_bytes = |expected: Ptr<i8>, value: Ptr<AsHexBytes>| {
            rt::object!(out = ostringstream::construct());
            print_as_hex_bytes(out.cast(), value);
            rt::object!(string, mut result = out.str());
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i8>, string, ()>(c"expected".p(), c"result".p(), expected.p(), result.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/ostreams-unittest.cc".p(),
                        40,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        };
        // Little endian (default):
        test_as_hex_bytes(c"00".p(), Ptr::to(&mut AsHexBytes::new(0, 1, ByteOrder::LittleEndian)));
        test_as_hex_bytes(Ptr::new(rt::EMPTY.as_ptr()), Ptr::to(&mut AsHexBytes::new(0, 0, ByteOrder::LittleEndian)));
        test_as_hex_bytes(c"23 01".p(), Ptr::to(&mut AsHexBytes::new(0x123, 1, ByteOrder::LittleEndian)));
        test_as_hex_bytes(c"23 01".p(), Ptr::to(&mut AsHexBytes::new(0x123, 1, ByteOrder::LittleEndian)));
        test_as_hex_bytes(c"23 01".p(), Ptr::to(&mut AsHexBytes::new(0x123, 2, ByteOrder::LittleEndian)));
        test_as_hex_bytes(c"23 01 00".p(), Ptr::to(&mut AsHexBytes::new(0x123, 3, ByteOrder::LittleEndian)));
        test_as_hex_bytes(c"ff ff ff ff".p(), Ptr::to(&mut AsHexBytes::new(0xFFFFFFFF, 1, ByteOrder::LittleEndian)));
        test_as_hex_bytes(c"00 00 00 00".p(), Ptr::to(&mut AsHexBytes::new(0, 4, ByteOrder::LittleEndian)));
        test_as_hex_bytes(c"56 34 12".p(), Ptr::to(&mut AsHexBytes::new(0x123456, 1, ByteOrder::LittleEndian)));
        // Big endian:
        test_as_hex_bytes(c"00".p(), Ptr::to(&mut AsHexBytes::new(0, 1, ByteOrder::BigEndian)));
        test_as_hex_bytes(Ptr::new(rt::EMPTY.as_ptr()), Ptr::to(&mut AsHexBytes::new(0, 0, ByteOrder::BigEndian)));
        test_as_hex_bytes(c"01 23".p(), Ptr::to(&mut AsHexBytes::new(0x123, 1, ByteOrder::BigEndian)));
        test_as_hex_bytes(c"01 23".p(), Ptr::to(&mut AsHexBytes::new(0x123, 1, ByteOrder::BigEndian)));
        test_as_hex_bytes(c"01 23".p(), Ptr::to(&mut AsHexBytes::new(0x123, 2, ByteOrder::BigEndian)));
        test_as_hex_bytes(c"00 01 23".p(), Ptr::to(&mut AsHexBytes::new(0x123, 3, ByteOrder::BigEndian)));
        test_as_hex_bytes(
            c"ff ff ff ff".p(),
            Ptr::to(&mut AsHexBytes::new(0xFFFFFFFF, ByteOrder::BigEndian as u8, ByteOrder::LittleEndian)),
        );
        test_as_hex_bytes(c"00 00 00 00".p(), Ptr::to(&mut AsHexBytes::new(0, 4, ByteOrder::BigEndian)));
        test_as_hex_bytes(c"12 34 56".p(), Ptr::to(&mut AsHexBytes::new(0x123456, 1, ByteOrder::BigEndian)));
    }
}

pub static OSTREAM_AS_HEX_BYTES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ostream_as_hex_bytes_test_test_info() {
    *OSTREAM_AS_HEX_BYTES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ostream".p(), rt::zeroed!(allocator<i8>))).0),
            c"AsHexBytes".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ostreams-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    35,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ostreams-unittest.cc".p(),
                35,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ostreams-unittest.cc".p(),
                35,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrOstreamAsHexBytesTest>(TestFactoryImpl::<
                    OstreamAsHexBytesTest,
                >::new_ostream_as_hex_bytes_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl OstreamAsHexBytesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OSTREAM_AS_HEX_BYTES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: OstreamAsHexBytesTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));
