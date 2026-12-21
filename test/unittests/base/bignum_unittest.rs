// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/bignum-unittest.cc

use std::ptr;
use crate::imports::strcmp;
use crate::lib::memory::{
    UniquePtrBignumTestAddBignumTest, UniquePtrBignumTestAssignPowerUInt16Test, UniquePtrBignumTestAssignTest,
    UniquePtrBignumTestCompareTest, UniquePtrBignumTestDivideModuloIntBignumTest,
    UniquePtrBignumTestMultiplyUInt32Test, UniquePtrBignumTestMultiplyUInt64Test, UniquePtrBignumTestPlusCompareTest,
    UniquePtrBignumTestShiftLeftTest, UniquePtrBignumTestSquareTest, UniquePtrBignumTestSubtractBignumTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::numbers::bignum::Bignum;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub const BUFFER_SIZE: i32 = 1024;

pub unsafe fn assign_hex_string(bignum: Ptr<Bignum>, str_: Ptr<i8>) {
    bignum.assign_hex_string(string_view::from_value(str_));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTestAssignTest {
    pub base: Test,
}

rt::derives!(BignumTestAssignTest, base: Test);

impl BignumTestAssignTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer, [i8; BUFFER_SIZE as usize]);
        rt::local!(bignum = Bignum::construct());
        rt::local!(bignum2 = Bignum::construct());
        bignum.assign_uint16(0);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            29
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"0".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"0\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            30
        );
        bignum.assign_uint16(0xA);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            32
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"A".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"A\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            33
        );
        bignum.assign_uint16(0x20);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            35
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"20".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"20\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            36
        );
        bignum.assign_uint64(0);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            39
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"0".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"0\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            40
        );
        bignum.assign_uint64(0xA);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            42
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"A".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"A\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            43
        );
        bignum.assign_uint64(0x20);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            45
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"20".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"20\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            46
        );
        bignum.assign_uint64(0x100);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            48
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"100".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"100\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            49
        );
        // The first real test, since this will not fit into one bigit.
        bignum.assign_uint64(0x12345678);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            53
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"12345678".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"12345678\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            54
        );
        let mut big: usize = 0xFFFF_FFFF_FFFF_FFFF;
        bignum.assign_uint64(big);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            58
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFFFFFFFFFFF".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFFFFFFFFFFF\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            59
        );
        big = 0x1234_5678_9ABC_DEF0;
        bignum.assign_uint64(big);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            63
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"123456789ABCDEF0".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"123456789ABCDEF0\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            64
        );
        bignum2.assign_bignum(bignum);
        expect_true!(
            bignum2.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum2.ToHexString(buffer, kBufferSize)",
            67
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"123456789ABCDEF0".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"123456789ABCDEF0\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            68
        );
        assign_hex_string(bignum, c"0".p());
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            71
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"0".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"0\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            72
        );
        assign_hex_string(bignum, c"123456789ABCDEF0".p());
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            75
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"123456789ABCDEF0".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"123456789ABCDEF0\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            76
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BignumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Assign".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bignum-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    24,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bignum-unittest.cc".p(), 24),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                24,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBignumTestAssignTest>(
                    TestFactoryImpl::<BignumTestAssignTest>::new_bignum_test_assign_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BignumTestAssignTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_TEST_ASSIGN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTestAssignTestVtable {
    pub destroy: unsafe fn(*mut BignumTestAssignTest),
    pub delete: unsafe fn(*mut BignumTestAssignTest),
    pub set_up: unsafe fn(*mut BignumTestAssignTest),
    pub tear_down: unsafe fn(*mut BignumTestAssignTest),
    pub test_body: unsafe fn(*mut BignumTestAssignTest),
    pub setup: unsafe fn(*mut BignumTestAssignTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_TEST_ASSIGN_TEST_VTABLE: rt::Const<(rt::VTable<BignumTestAssignTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BignumTestAssignTestVtable {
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
pub struct BignumTestShiftLeftTest {
    pub base: Test,
}

rt::derives!(BignumTestShiftLeftTest, base: Test);

impl BignumTestShiftLeftTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer, [i8; BUFFER_SIZE as usize]);
        rt::local!(bignum = Bignum::construct());
        assign_hex_string(bignum, c"0".p());
        bignum.shift_left(100);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            84
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"0".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"0\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            85
        );
        assign_hex_string(bignum, c"1".p());
        bignum.shift_left(1);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            89
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"2".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"2\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            90
        );
        assign_hex_string(bignum, c"1".p());
        bignum.shift_left(4);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            94
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            95
        );
        assign_hex_string(bignum, c"1".p());
        bignum.shift_left(32);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            99
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"100000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"100000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            100
        );
        assign_hex_string(bignum, c"1".p());
        bignum.shift_left(64);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            104
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            105
        );
        assign_hex_string(bignum, c"123456789ABCDEF".p());
        bignum.shift_left(64);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            109
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"123456789ABCDEF0000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"123456789ABCDEF0000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            110
        );
        bignum.shift_left(1);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            112
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"2468ACF13579BDE0000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"2468ACF13579BDE0000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            113
        );
    }
}

pub static BIGNUM_TEST_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bignum_test_shift_left_test_test_info() {
    *BIGNUM_TEST_SHIFT_LEFT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BignumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ShiftLeft".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bignum-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    79,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bignum-unittest.cc".p(), 79),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                79,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBignumTestShiftLeftTest>(TestFactoryImpl::<
                    BignumTestShiftLeftTest,
                >::new_bignum_test_shift_left_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BignumTestShiftLeftTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_TEST_SHIFT_LEFT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTestShiftLeftTestVtable {
    pub destroy: unsafe fn(*mut BignumTestShiftLeftTest),
    pub delete: unsafe fn(*mut BignumTestShiftLeftTest),
    pub set_up: unsafe fn(*mut BignumTestShiftLeftTest),
    pub tear_down: unsafe fn(*mut BignumTestShiftLeftTest),
    pub test_body: unsafe fn(*mut BignumTestShiftLeftTest),
    pub setup: unsafe fn(*mut BignumTestShiftLeftTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_TEST_SHIFT_LEFT_TEST_VTABLE: rt::Const<(rt::VTable<BignumTestShiftLeftTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BignumTestShiftLeftTestVtable {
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
pub struct BignumTestAddBignumTest {
    pub base: Test,
}

rt::derives!(BignumTestAddBignumTest, base: Test);

impl BignumTestAddBignumTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer, [i8; BUFFER_SIZE as usize]);
        rt::local!(bignum = Bignum::construct());
        rt::local!(other = Bignum::construct());
        assign_hex_string(other, c"1".p());
        assign_hex_string(bignum, c"0".p());
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            124
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            125
        );
        assign_hex_string(bignum, c"1".p());
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            129
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"2".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"2\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            130
        );
        assign_hex_string(bignum, c"FFFFFFF".p());
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            134
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            135
        );
        assign_hex_string(bignum, c"FFFFFFFFFFFFFF".p());
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            139
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"100000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"100000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            140
        );
        assign_hex_string(bignum, c"10000000000000000000000000000000000000000000".p());
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            144
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10000000000000000000000000000000000000000001".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10000000000000000000000000000000000000000001\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            145
        );
        assign_hex_string(other, c"1000000000000".p());
        assign_hex_string(bignum, c"1".p());
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            151
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1000000000001".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1000000000001\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            152
        );
        assign_hex_string(bignum, c"FFFFFFF".p());
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            156
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"100000FFFFFFF".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"100000FFFFFFF\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            157
        );
        assign_hex_string(bignum, c"10000000000000000000000000000000000000000000".p());
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            161
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10000000000000000000000000000001000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10000000000000000000000000000001000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            162
        );
        assign_hex_string(bignum, c"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF".p());
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            166
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1000000000000000000000000000000FFFFFFFFFFFF".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1000000000000000000000000000000FFFFFFFFFFFF\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            167
        );
        bignum.assign_uint16(1);
        bignum.shift_left(100);
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            172
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10000000000001000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10000000000001000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            173
        );
        other.shift_left(64);
        // other == "10000000000000000000000000000"

        bignum.assign_uint16(1);
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            180
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10000000000000000000000000001".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10000000000000000000000000001\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            181
        );
        assign_hex_string(bignum, c"FFFFFFF".p());
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            185
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1000000000000000000000FFFFFFF".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1000000000000000000000FFFFFFF\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            186
        );
        assign_hex_string(bignum, c"10000000000000000000000000000000000000000000".p());
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            190
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10000000000000010000000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10000000000000010000000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            191
        );
        assign_hex_string(bignum, c"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF".p());
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            195
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"100000000000000FFFFFFFFFFFFFFFFFFFFFFFFFFFF".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"100000000000000FFFFFFFFFFFFFFFFFFFFFFFFFFFF\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            196
        );
        bignum.assign_uint16(1);
        bignum.shift_left(100);
        bignum.add_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            201
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10010000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10010000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            202
        );
    }
}

pub static BIGNUM_TEST_ADD_BIGNUM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bignum_test_add_bignum_test_test_info() {
    *BIGNUM_TEST_ADD_BIGNUM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BignumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AddBignum".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bignum-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    116,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                116,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                116,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBignumTestAddBignumTest>(TestFactoryImpl::<
                    BignumTestAddBignumTest,
                >::new_bignum_test_add_bignum_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BignumTestAddBignumTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_TEST_ADD_BIGNUM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTestAddBignumTestVtable {
    pub destroy: unsafe fn(*mut BignumTestAddBignumTest),
    pub delete: unsafe fn(*mut BignumTestAddBignumTest),
    pub set_up: unsafe fn(*mut BignumTestAddBignumTest),
    pub tear_down: unsafe fn(*mut BignumTestAddBignumTest),
    pub test_body: unsafe fn(*mut BignumTestAddBignumTest),
    pub setup: unsafe fn(*mut BignumTestAddBignumTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_TEST_ADD_BIGNUM_TEST_VTABLE: rt::Const<(rt::VTable<BignumTestAddBignumTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BignumTestAddBignumTestVtable {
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
pub struct BignumTestSubtractBignumTest {
    pub base: Test,
}

rt::derives!(BignumTestSubtractBignumTest, base: Test);

impl BignumTestSubtractBignumTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer, [i8; BUFFER_SIZE as usize]);
        rt::local!(bignum = Bignum::construct());
        rt::local!(other = Bignum::construct());
        assign_hex_string(bignum, c"1".p());
        assign_hex_string(other, c"0".p());
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            213
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            214
        );
        assign_hex_string(bignum, c"2".p());
        assign_hex_string(other, c"0".p());
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            219
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"2".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"2\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            220
        );
        assign_hex_string(bignum, c"10000000".p());
        assign_hex_string(other, c"1".p());
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            225
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFF".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFF\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            226
        );
        assign_hex_string(bignum, c"100000000000000".p());
        assign_hex_string(other, c"1".p());
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            231
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFFFFFFFFF".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFFFFFFFFF\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            232
        );
        assign_hex_string(bignum, c"10000000000000000000000000000000000000000001".p());
        assign_hex_string(other, c"1".p());
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            237
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10000000000000000000000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10000000000000000000000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            238
        );
        assign_hex_string(bignum, c"1000000000001".p());
        assign_hex_string(other, c"1000000000000".p());
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            243
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            244
        );
        assign_hex_string(bignum, c"100000FFFFFFF".p());
        assign_hex_string(other, c"1000000000000".p());
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            249
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFF".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFF\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            250
        );
        assign_hex_string(bignum, c"10000000000000000000000000000001000000000000".p());
        assign_hex_string(other, c"1000000000000".p());
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            255
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10000000000000000000000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10000000000000000000000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            256
        );
        assign_hex_string(bignum, c"1000000000000000000000000000000FFFFFFFFFFFF".p());
        assign_hex_string(other, c"1000000000000".p());
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            261
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            262
        );
        bignum.assign_uint16(1);
        bignum.shift_left(100);
        // "10 0000 0000 0000 0000 0000 0000"
        assign_hex_string(other, c"1000000000000".p());
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            269
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFFFFFFFF000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFFFFFFFF000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            270
        );
        assign_hex_string(other, c"1000000000000".p());
        other.shift_left(48);
        // other == "1000000000000000000000000"

        bignum.assign_uint16(1);
        bignum.shift_left(100);
        // bignum == "10000000000000000000000000"
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            280
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"F000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"F000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            281
        );
        other.assign_uint16(1);
        other.shift_left(35);
        // other == "800000000"
        assign_hex_string(bignum, c"FFFFFFF".p());
        bignum.shift_left(60);
        // bignum = FFFFFFF000000000000000
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            290
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFEFFFFFF800000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFEFFFFFF800000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            291
        );
        assign_hex_string(bignum, c"10000000000000000000000000000000000000000000".p());
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            295
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF800000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF800000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            296
        );
        assign_hex_string(bignum, c"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF".p());
        bignum.subtract_bignum(other);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            300
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF7FFFFFFFF".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF7FFFFFFFF\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            301
        );
    }
}

pub static BIGNUM_TEST_SUBTRACT_BIGNUM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bignum_test_subtract_bignum_test_test_info() {
    *BIGNUM_TEST_SUBTRACT_BIGNUM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BignumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SubtractBignum".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bignum-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    205,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                205,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                205,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBignumTestSubtractBignumTest>(
                    TestFactoryImpl::<BignumTestSubtractBignumTest>::new_bignum_test_subtract_bignum_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BignumTestSubtractBignumTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_TEST_SUBTRACT_BIGNUM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTestSubtractBignumTestVtable {
    pub destroy: unsafe fn(*mut BignumTestSubtractBignumTest),
    pub delete: unsafe fn(*mut BignumTestSubtractBignumTest),
    pub set_up: unsafe fn(*mut BignumTestSubtractBignumTest),
    pub tear_down: unsafe fn(*mut BignumTestSubtractBignumTest),
    pub test_body: unsafe fn(*mut BignumTestSubtractBignumTest),
    pub setup: unsafe fn(*mut BignumTestSubtractBignumTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_TEST_SUBTRACT_BIGNUM_TEST_VTABLE: rt::Const<(rt::VTable<BignumTestSubtractBignumTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BignumTestSubtractBignumTestVtable {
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
pub struct BignumTestMultiplyUInt32Test {
    pub base: Test,
}

rt::derives!(BignumTestMultiplyUInt32Test, base: Test);

impl BignumTestMultiplyUInt32Test {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer, [i8; BUFFER_SIZE as usize]);
        rt::local!(bignum = Bignum::construct());
        assign_hex_string(bignum, c"0".p());
        bignum.multiply_by_uint32(0x25);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            310
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"0".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"0\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            311
        );
        assign_hex_string(bignum, c"2".p());
        bignum.multiply_by_uint32(5);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            315
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"A".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"A\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            316
        );
        assign_hex_string(bignum, c"10000000".p());
        bignum.multiply_by_uint32(9);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            320
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"90000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"90000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            321
        );
        assign_hex_string(bignum, c"100000000000000".p());
        bignum.multiply_by_uint32(0xFFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            325
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFF00000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFF00000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            326
        );
        assign_hex_string(bignum, c"100000000000000".p());
        bignum.multiply_by_uint32(0xFFFFFFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            330
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFFF00000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFFF00000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            331
        );
        assign_hex_string(bignum, c"1234567ABCD".p());
        bignum.multiply_by_uint32(0xFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            335
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"12333335552433".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"12333335552433\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            336
        );
        assign_hex_string(bignum, c"1234567ABCD".p());
        bignum.multiply_by_uint32(0xFFFFFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            340
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"12345679998A985433".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"12345679998A985433\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            341
        );
        assign_hex_string(bignum, c"FFFFFFFFFFFFFFFF".p());
        bignum.multiply_by_uint32(2);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            345
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1FFFFFFFFFFFFFFFE".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1FFFFFFFFFFFFFFFE\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            346
        );
        assign_hex_string(bignum, c"FFFFFFFFFFFFFFFF".p());
        bignum.multiply_by_uint32(4);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            350
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"3FFFFFFFFFFFFFFFC".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"3FFFFFFFFFFFFFFFC\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            351
        );
        assign_hex_string(bignum, c"FFFFFFFFFFFFFFFF".p());
        bignum.multiply_by_uint32(0xF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            355
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"EFFFFFFFFFFFFFFF1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"EFFFFFFFFFFFFFFF1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            356
        );
        assign_hex_string(bignum, c"FFFFFFFFFFFFFFFF".p());
        bignum.multiply_by_uint32(0xFFFFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            360
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFEFFFFFFFFFF000001".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFEFFFFFFFFFF000001\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            361
        );
        bignum.assign_uint16(1);
        bignum.shift_left(100);
        // "10 0000 0000 0000 0000 0000 0000"
        bignum.multiply_by_uint32(2);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            367
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"20000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"20000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            368
        );
        bignum.assign_uint16(1);
        bignum.shift_left(100);
        // "10 0000 0000 0000 0000 0000 0000"
        bignum.multiply_by_uint32(0xF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            374
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"F0000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"F0000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            375
        );
        bignum.assign_uint16(0xFFFF);
        bignum.shift_left(100);
        // "FFFF0 0000 0000 0000 0000 0000 0000"
        bignum.multiply_by_uint32(0xFFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            381
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFE00010000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFE00010000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            382
        );
        bignum.assign_uint16(0xFFFF);
        bignum.shift_left(100);
        // "FFFF0 0000 0000 0000 0000 0000 0000"
        bignum.multiply_by_uint32(0xFFFFFFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            388
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFEFFFF00010000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFEFFFF00010000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            389
        );
        bignum.assign_uint16(0xFFFF);
        bignum.shift_left(100);
        // "FFFF0 0000 0000 0000 0000 0000 0000"
        bignum.multiply_by_uint32(0xFFFFFFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            395
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFEFFFF00010000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFEFFFF00010000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            396
        );
        bignum.assign_uint64(15611230384529777);
        bignum.multiply_by_uint32(10000000);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            400
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"210EDD6D4CDD2580EE80".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"210EDD6D4CDD2580EE80\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            401
        );
    }
}

pub static BIGNUM_TEST_MULTIPLY_UINT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bignum_test_multiply_uint32_test_test_info() {
    *BIGNUM_TEST_MULTIPLY_UINT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BignumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MultiplyUInt32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bignum-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    304,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                304,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                304,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBignumTestMultiplyUInt32Test>(
                    TestFactoryImpl::<BignumTestMultiplyUInt32Test>::new_bignum_test_multiply_uint32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BignumTestMultiplyUInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_TEST_MULTIPLY_UINT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTestMultiplyUInt32TestVtable {
    pub destroy: unsafe fn(*mut BignumTestMultiplyUInt32Test),
    pub delete: unsafe fn(*mut BignumTestMultiplyUInt32Test),
    pub set_up: unsafe fn(*mut BignumTestMultiplyUInt32Test),
    pub tear_down: unsafe fn(*mut BignumTestMultiplyUInt32Test),
    pub test_body: unsafe fn(*mut BignumTestMultiplyUInt32Test),
    pub setup: unsafe fn(*mut BignumTestMultiplyUInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_TEST_MULTIPLY_UINT32_TEST_VTABLE: rt::Const<(rt::VTable<BignumTestMultiplyUInt32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BignumTestMultiplyUInt32TestVtable {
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
pub struct BignumTestMultiplyUInt64Test {
    pub base: Test,
}

rt::derives!(BignumTestMultiplyUInt64Test, base: Test);

impl BignumTestMultiplyUInt64Test {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer, [i8; BUFFER_SIZE as usize]);
        rt::local!(bignum = Bignum::construct());
        assign_hex_string(bignum, c"0".p());
        bignum.multiply_by_uint64(0x25);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            410
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"0".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"0\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            411
        );
        assign_hex_string(bignum, c"2".p());
        bignum.multiply_by_uint64(5);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            415
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"A".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"A\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            416
        );
        assign_hex_string(bignum, c"10000000".p());
        bignum.multiply_by_uint64(9);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            420
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"90000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"90000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            421
        );
        assign_hex_string(bignum, c"100000000000000".p());
        bignum.multiply_by_uint64(0xFFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            425
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFF00000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFF00000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            426
        );
        assign_hex_string(bignum, c"100000000000000".p());
        bignum.multiply_by_uint64(0xFFFF_FFFF_FFFF_FFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            430
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFFFFFFFFFFF00000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFFFFFFFFFFF00000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            431
        );
        assign_hex_string(bignum, c"1234567ABCD".p());
        bignum.multiply_by_uint64(0xFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            435
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"12333335552433".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"12333335552433\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            436
        );
        assign_hex_string(bignum, c"1234567ABCD".p());
        bignum.multiply_by_uint64(0xFF_FFFF_FFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            440
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1234567ABCBDCBA985433".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1234567ABCBDCBA985433\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            441
        );
        assign_hex_string(bignum, c"FFFFFFFFFFFFFFFF".p());
        bignum.multiply_by_uint64(2);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            445
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1FFFFFFFFFFFFFFFE".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1FFFFFFFFFFFFFFFE\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            446
        );
        assign_hex_string(bignum, c"FFFFFFFFFFFFFFFF".p());
        bignum.multiply_by_uint64(4);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            450
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"3FFFFFFFFFFFFFFFC".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"3FFFFFFFFFFFFFFFC\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            451
        );
        assign_hex_string(bignum, c"FFFFFFFFFFFFFFFF".p());
        bignum.multiply_by_uint64(0xF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            455
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"EFFFFFFFFFFFFFFF1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"EFFFFFFFFFFFFFFF1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            456
        );
        assign_hex_string(bignum, c"FFFFFFFFFFFFFFFF".p());
        bignum.multiply_by_uint64(0xFFFF_FFFF_FFFF_FFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            460
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFFFFFFFFFFE0000000000000001".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFFFFFFFFFFE0000000000000001\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            461
        );
        bignum.assign_uint16(1);
        bignum.shift_left(100);
        // "10 0000 0000 0000 0000 0000 0000"
        bignum.multiply_by_uint64(2);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            467
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"20000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"20000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            468
        );
        bignum.assign_uint16(1);
        bignum.shift_left(100);
        // "10 0000 0000 0000 0000 0000 0000"
        bignum.multiply_by_uint64(0xF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            474
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"F0000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"F0000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            475
        );
        bignum.assign_uint16(0xFFFF);
        bignum.shift_left(100);
        // "FFFF0 0000 0000 0000 0000 0000 0000"
        bignum.multiply_by_uint64(0xFFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            481
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFE00010000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFE00010000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            482
        );
        bignum.assign_uint16(0xFFFF);
        bignum.shift_left(100);
        // "FFFF0 0000 0000 0000 0000 0000 0000"
        bignum.multiply_by_uint64(0xFFFFFFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            488
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFEFFFF00010000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFEFFFF00010000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            489
        );
        bignum.assign_uint16(0xFFFF);
        bignum.shift_left(100);
        // "FFFF0 0000 0000 0000 0000 0000 0000"
        bignum.multiply_by_uint64(0xFFFF_FFFF_FFFF_FFFF);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            495
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFEFFFFFFFFFFFF00010000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFEFFFFFFFFFFFF00010000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            496
        );
        bignum.assign_uint64(15611230384529777);
        bignum.multiply_by_uint64(0x8AC7_2304_89E8_0000);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            500
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1E10EE4B11D15A7F3DE7F3C7680000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1E10EE4B11D15A7F3DE7F3C7680000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            501
        );
    }
}

pub static BIGNUM_TEST_MULTIPLY_UINT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bignum_test_multiply_uint64_test_test_info() {
    *BIGNUM_TEST_MULTIPLY_UINT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BignumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MultiplyUInt64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bignum-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    404,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                404,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                404,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBignumTestMultiplyUInt64Test>(
                    TestFactoryImpl::<BignumTestMultiplyUInt64Test>::new_bignum_test_multiply_uint64_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BignumTestMultiplyUInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_TEST_MULTIPLY_UINT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTestMultiplyUInt64TestVtable {
    pub destroy: unsafe fn(*mut BignumTestMultiplyUInt64Test),
    pub delete: unsafe fn(*mut BignumTestMultiplyUInt64Test),
    pub set_up: unsafe fn(*mut BignumTestMultiplyUInt64Test),
    pub tear_down: unsafe fn(*mut BignumTestMultiplyUInt64Test),
    pub test_body: unsafe fn(*mut BignumTestMultiplyUInt64Test),
    pub setup: unsafe fn(*mut BignumTestMultiplyUInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_TEST_MULTIPLY_UINT64_TEST_VTABLE: rt::Const<(rt::VTable<BignumTestMultiplyUInt64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BignumTestMultiplyUInt64TestVtable {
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
pub struct BignumTestDivideModuloIntBignumTest {
    pub base: Test,
}

rt::derives!(BignumTestDivideModuloIntBignumTest, base: Test);

impl BignumTestDivideModuloIntBignumTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer, [i8; BUFFER_SIZE as usize]);
        rt::local!(bignum = Bignum::construct());
        rt::local!(other = Bignum::construct());
        rt::local!(third = Bignum::construct());
        bignum.assign_uint16(10);
        other.assign_uint16(2);
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut bignum.divide_modulo_int_bignum(other)),
            i32,
            u16,
            c"5",
            c"bignum.DivideModuloIntBignum(other)",
            c"../../test/unittests/base/bignum-unittest.cc",
            512
        );
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            513
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"0".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"0\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            514
        );
        bignum.assign_uint16(10);
        bignum.shift_left(500);
        other.assign_uint16(2);
        other.shift_left(500);
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut bignum.divide_modulo_int_bignum(other)),
            i32,
            u16,
            c"5",
            c"bignum.DivideModuloIntBignum(other)",
            c"../../test/unittests/base/bignum-unittest.cc",
            520
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"0".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"0\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            521
        );
        bignum.assign_uint16(11);
        other.assign_uint16(2);
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut bignum.divide_modulo_int_bignum(other)),
            i32,
            u16,
            c"5",
            c"bignum.DivideModuloIntBignum(other)",
            c"../../test/unittests/base/bignum-unittest.cc",
            525
        );
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            526
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            527
        );
        bignum.assign_uint16(10);
        bignum.shift_left(500);
        other.assign_uint16(1);
        bignum.add_bignum(other);
        other.assign_uint16(2);
        other.shift_left(500);
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut bignum.divide_modulo_int_bignum(other)),
            i32,
            u16,
            c"5",
            c"bignum.DivideModuloIntBignum(other)",
            c"../../test/unittests/base/bignum-unittest.cc",
            535
        );
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            536
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            537
        );
        bignum.assign_uint16(10);
        bignum.shift_left(500);
        other.assign_bignum(bignum);
        bignum.multiply_by_uint32(0x1234);
        third.assign_uint16(0xFFF);
        bignum.add_bignum(third);
        expect_eq!(
            Ptr::to(&mut 0x1234),
            Ptr::to(&mut bignum.divide_modulo_int_bignum(other)),
            i32,
            u16,
            c"0x1234",
            c"bignum.DivideModuloIntBignum(other)",
            c"../../test/unittests/base/bignum-unittest.cc",
            545
        );
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            546
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFF".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFF\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            547
        );
        bignum.assign_uint16(10);
        assign_hex_string(other, c"1234567890".p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut bignum.divide_modulo_int_bignum(other)),
            i32,
            u16,
            c"0",
            c"bignum.DivideModuloIntBignum(other)",
            c"../../test/unittests/base/bignum-unittest.cc",
            551
        );
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            552
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"A".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"A\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            553
        );
        assign_hex_string(bignum, c"12345678".p());
        assign_hex_string(other, c"3789012".p());
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut bignum.divide_modulo_int_bignum(other)),
            i32,
            u16,
            c"5",
            c"bignum.DivideModuloIntBignum(other)",
            c"../../test/unittests/base/bignum-unittest.cc",
            557
        );
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            558
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"D9861E".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"D9861E\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            559
        );
        assign_hex_string(bignum, c"70000001".p());
        assign_hex_string(other, c"1FFFFFFF".p());
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut bignum.divide_modulo_int_bignum(other)),
            i32,
            u16,
            c"3",
            c"bignum.DivideModuloIntBignum(other)",
            c"../../test/unittests/base/bignum-unittest.cc",
            563
        );
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            564
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10000004".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10000004\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            565
        );
        assign_hex_string(bignum, c"28000000".p());
        assign_hex_string(other, c"12A05F20".p());
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut bignum.divide_modulo_int_bignum(other)),
            i32,
            u16,
            c"2",
            c"bignum.DivideModuloIntBignum(other)",
            c"../../test/unittests/base/bignum-unittest.cc",
            569
        );
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            570
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"2BF41C0".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"2BF41C0\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            571
        );
        bignum.assign_uint16(10);
        bignum.shift_left(500);
        other.assign_bignum(bignum);
        bignum.multiply_by_uint32(0x1234);
        third.assign_uint16(0xFFF);
        other.subtract_bignum(third);
        expect_eq!(
            Ptr::to(&mut 0x1234),
            Ptr::to(&mut bignum.divide_modulo_int_bignum(other)),
            i32,
            u16,
            c"0x1234",
            c"bignum.DivideModuloIntBignum(other)",
            c"../../test/unittests/base/bignum-unittest.cc",
            579
        );
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            580
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1232DCC".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1232DCC\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            581
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut bignum.divide_modulo_int_bignum(other)),
            i32,
            u16,
            c"0",
            c"bignum.DivideModuloIntBignum(other)",
            c"../../test/unittests/base/bignum-unittest.cc",
            582
        );
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            583
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1232DCC".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1232DCC\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            584
        );
    }
}

pub static BIGNUM_TEST_DIVIDE_MODULO_INT_BIGNUM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bignum_test_divide_modulo_int_bignum_test_test_info() {
    *BIGNUM_TEST_DIVIDE_MODULO_INT_BIGNUM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BignumTest".p(), rt::zeroed!(allocator<i8>))).0), c"DivideModuloIntBignum".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/bignum-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 504)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bignum-unittest.cc".p(), 504), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/bignum-unittest.cc".p(), 504), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBignumTestDivideModuloIntBignumTest>(TestFactoryImpl::<BignumTestDivideModuloIntBignumTest>::new_bignum_test_divide_modulo_int_bignum_test())).0).release().cast())
    };
}

impl BignumTestDivideModuloIntBignumTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_TEST_DIVIDE_MODULO_INT_BIGNUM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTestDivideModuloIntBignumTestVtable {
    pub destroy: unsafe fn(*mut BignumTestDivideModuloIntBignumTest),
    pub delete: unsafe fn(*mut BignumTestDivideModuloIntBignumTest),
    pub set_up: unsafe fn(*mut BignumTestDivideModuloIntBignumTest),
    pub tear_down: unsafe fn(*mut BignumTestDivideModuloIntBignumTest),
    pub test_body: unsafe fn(*mut BignumTestDivideModuloIntBignumTest),
    pub setup: unsafe fn(*mut BignumTestDivideModuloIntBignumTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_TEST_DIVIDE_MODULO_INT_BIGNUM_TEST_VTABLE: rt::Const<(
    rt::VTable<BignumTestDivideModuloIntBignumTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BignumTestDivideModuloIntBignumTestVtable {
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
pub struct BignumTestCompareTest {
    pub base: Test,
}

rt::derives!(BignumTestCompareTest, base: Test);

impl BignumTestCompareTest {
    pub unsafe fn test_body(&self) {
        rt::local!(bignum1 = Bignum::construct());
        rt::local!(bignum2 = Bignum::construct());
        bignum1.assign_uint16(1);
        bignum2.assign_uint16(1);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"0",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            592
        );
        expect_true!(
            Bignum::equal(bignum1, bignum2),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"Bignum::Equal(bignum1, bignum2)",
            593
        );
        expect_true!(
            Bignum::less_equal(bignum1, bignum2),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"Bignum::LessEqual(bignum1, bignum2)",
            594
        );
        expect_true!(
            !Bignum::less(bignum1, bignum2),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"!Bignum::Less(bignum1, bignum2)",
            595
        );
        bignum1.assign_uint16(0);
        bignum2.assign_uint16(1);
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"-1",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            599
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::compare(bignum2, bignum1)),
            i32,
            i32,
            c"+1",
            c"Bignum::Compare(bignum2, bignum1)",
            c"../../test/unittests/base/bignum-unittest.cc",
            600
        );
        expect_true!(
            !Bignum::equal(bignum1, bignum2),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"!Bignum::Equal(bignum1, bignum2)",
            601
        );
        expect_true!(
            !Bignum::equal(bignum2, bignum1),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"!Bignum::Equal(bignum2, bignum1)",
            602
        );
        expect_true!(
            Bignum::less_equal(bignum1, bignum2),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"Bignum::LessEqual(bignum1, bignum2)",
            603
        );
        expect_true!(
            !Bignum::less_equal(bignum2, bignum1),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"!Bignum::LessEqual(bignum2, bignum1)",
            604
        );
        expect_true!(
            Bignum::less(bignum1, bignum2),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"Bignum::Less(bignum1, bignum2)",
            605
        );
        expect_true!(
            !Bignum::less(bignum2, bignum1),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"!Bignum::Less(bignum2, bignum1)",
            606
        );
        assign_hex_string(bignum1, c"1234567890ABCDEF12345".p());
        assign_hex_string(bignum2, c"1234567890ABCDEF12345".p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"0",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            610
        );
        assign_hex_string(bignum1, c"1234567890ABCDEF12345".p());
        assign_hex_string(bignum2, c"1234567890ABCDEF12346".p());
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"-1",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            614
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::compare(bignum2, bignum1)),
            i32,
            i32,
            c"+1",
            c"Bignum::Compare(bignum2, bignum1)",
            c"../../test/unittests/base/bignum-unittest.cc",
            615
        );
        assign_hex_string(bignum1, c"1234567890ABCDEF12345".p());
        bignum1.shift_left(500);
        assign_hex_string(bignum2, c"1234567890ABCDEF12345".p());
        bignum2.shift_left(500);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"0",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            621
        );
        assign_hex_string(bignum1, c"1234567890ABCDEF12345".p());
        bignum1.shift_left(500);
        assign_hex_string(bignum2, c"1234567890ABCDEF12346".p());
        bignum2.shift_left(500);
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"-1",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            627
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::compare(bignum2, bignum1)),
            i32,
            i32,
            c"+1",
            c"Bignum::Compare(bignum2, bignum1)",
            c"../../test/unittests/base/bignum-unittest.cc",
            628
        );
        bignum1.assign_uint16(1);
        bignum1.shift_left(64);
        assign_hex_string(bignum2, c"10000000000000000".p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"0",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            633
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::compare(bignum2, bignum1)),
            i32,
            i32,
            c"0",
            c"Bignum::Compare(bignum2, bignum1)",
            c"../../test/unittests/base/bignum-unittest.cc",
            634
        );
        bignum1.assign_uint16(1);
        bignum1.shift_left(64);
        assign_hex_string(bignum2, c"10000000000000001".p());
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"-1",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            639
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::compare(bignum2, bignum1)),
            i32,
            i32,
            c"+1",
            c"Bignum::Compare(bignum2, bignum1)",
            c"../../test/unittests/base/bignum-unittest.cc",
            640
        );
        bignum1.assign_uint16(1);
        bignum1.shift_left(96);
        assign_hex_string(bignum2, c"10000000000000001".p());
        bignum2.shift_left(32);
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"-1",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            646
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::compare(bignum2, bignum1)),
            i32,
            i32,
            c"+1",
            c"Bignum::Compare(bignum2, bignum1)",
            c"../../test/unittests/base/bignum-unittest.cc",
            647
        );
        assign_hex_string(bignum1, c"FFFFFFFFFFFFFFFF".p());
        bignum2.assign_uint16(1);
        bignum2.shift_left(64);
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"-1",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            652
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::compare(bignum2, bignum1)),
            i32,
            i32,
            c"+1",
            c"Bignum::Compare(bignum2, bignum1)",
            c"../../test/unittests/base/bignum-unittest.cc",
            653
        );
        assign_hex_string(bignum1, c"FFFFFFFFFFFFFFFF".p());
        bignum1.shift_left(32);
        bignum2.assign_uint16(1);
        bignum2.shift_left(96);
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"-1",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            659
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::compare(bignum2, bignum1)),
            i32,
            i32,
            c"+1",
            c"Bignum::Compare(bignum2, bignum1)",
            c"../../test/unittests/base/bignum-unittest.cc",
            660
        );
        assign_hex_string(bignum1, c"FFFFFFFFFFFFFFFF".p());
        bignum1.shift_left(32);
        bignum2.assign_uint16(1);
        bignum2.shift_left(95);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"+1",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            666
        );
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::compare(bignum2, bignum1)),
            i32,
            i32,
            c"-1",
            c"Bignum::Compare(bignum2, bignum1)",
            c"../../test/unittests/base/bignum-unittest.cc",
            667
        );
        assign_hex_string(bignum1, c"FFFFFFFFFFFFFFFF".p());
        bignum1.shift_left(32);
        bignum2.assign_uint16(1);
        bignum2.shift_left(100);
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"-1",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            673
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::compare(bignum2, bignum1)),
            i32,
            i32,
            c"+1",
            c"Bignum::Compare(bignum2, bignum1)",
            c"../../test/unittests/base/bignum-unittest.cc",
            674
        );
        assign_hex_string(bignum1, c"100000000000000".p());
        bignum2.assign_uint16(1);
        bignum2.shift_left(14 * 4);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"0",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            679
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::compare(bignum2, bignum1)),
            i32,
            i32,
            c"0",
            c"Bignum::Compare(bignum2, bignum1)",
            c"../../test/unittests/base/bignum-unittest.cc",
            680
        );
        assign_hex_string(bignum1, c"100000000000001".p());
        bignum2.assign_uint16(1);
        bignum2.shift_left(14 * 4);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"+1",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            685
        );
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::compare(bignum2, bignum1)),
            i32,
            i32,
            c"-1",
            c"Bignum::Compare(bignum2, bignum1)",
            c"../../test/unittests/base/bignum-unittest.cc",
            686
        );
        assign_hex_string(bignum1, c"200000000000000".p());
        bignum2.assign_uint16(3);
        bignum2.shift_left(14 * 4);
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::compare(bignum1, bignum2)),
            i32,
            i32,
            c"-1",
            c"Bignum::Compare(bignum1, bignum2)",
            c"../../test/unittests/base/bignum-unittest.cc",
            691
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::compare(bignum2, bignum1)),
            i32,
            i32,
            c"+1",
            c"Bignum::Compare(bignum2, bignum1)",
            c"../../test/unittests/base/bignum-unittest.cc",
            692
        );
    }
}

pub static BIGNUM_TEST_COMPARE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bignum_test_compare_test_test_info() {
    *BIGNUM_TEST_COMPARE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BignumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Compare".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bignum-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    587,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                587,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                587,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBignumTestCompareTest>(TestFactoryImpl::<
                    BignumTestCompareTest,
                >::new_bignum_test_compare_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BignumTestCompareTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_TEST_COMPARE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTestCompareTestVtable {
    pub destroy: unsafe fn(*mut BignumTestCompareTest),
    pub delete: unsafe fn(*mut BignumTestCompareTest),
    pub set_up: unsafe fn(*mut BignumTestCompareTest),
    pub tear_down: unsafe fn(*mut BignumTestCompareTest),
    pub test_body: unsafe fn(*mut BignumTestCompareTest),
    pub setup: unsafe fn(*mut BignumTestCompareTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_TEST_COMPARE_TEST_VTABLE: rt::Const<(rt::VTable<BignumTestCompareTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BignumTestCompareTestVtable {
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
pub struct BignumTestPlusCompareTest {
    pub base: Test,
}

rt::derives!(BignumTestPlusCompareTest, base: Test);

impl BignumTestPlusCompareTest {
    pub unsafe fn test_body(&self) {
        rt::local!(a = Bignum::construct());
        rt::local!(b = Bignum::construct());
        rt::local!(c = Bignum::construct());
        a.assign_uint16(1);
        b.assign_uint16(0);
        c.assign_uint16(1);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"0",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            702
        );
        expect_true!(
            Bignum::plus_equal(a, b, c),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"Bignum::PlusEqual(a, b, c)",
            703
        );
        expect_true!(
            Bignum::plus_less_equal(a, b, c),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"Bignum::PlusLessEqual(a, b, c)",
            704
        );
        expect_true!(
            !Bignum::plus_less(a, b, c),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"!Bignum::PlusLess(a, b, c)",
            705
        );
        a.assign_uint16(0);
        b.assign_uint16(0);
        c.assign_uint16(1);
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"-1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            710
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::plus_compare(c, b, a)),
            i32,
            i32,
            c"+1",
            c"Bignum::PlusCompare(c, b, a)",
            c"../../test/unittests/base/bignum-unittest.cc",
            711
        );
        expect_true!(
            !Bignum::plus_equal(a, b, c),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"!Bignum::PlusEqual(a, b, c)",
            712
        );
        expect_true!(
            !Bignum::plus_equal(c, b, a),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"!Bignum::PlusEqual(c, b, a)",
            713
        );
        expect_true!(
            Bignum::plus_less_equal(a, b, c),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"Bignum::PlusLessEqual(a, b, c)",
            714
        );
        expect_true!(
            !Bignum::plus_less_equal(c, b, a),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"!Bignum::PlusLessEqual(c, b, a)",
            715
        );
        expect_true!(
            Bignum::plus_less(a, b, c),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"Bignum::PlusLess(a, b, c)",
            716
        );
        expect_true!(
            !Bignum::plus_less(c, b, a),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"!Bignum::PlusLess(c, b, a)",
            717
        );
        assign_hex_string(a, c"1234567890ABCDEF12345".p());
        b.assign_uint16(1);
        assign_hex_string(c, c"1234567890ABCDEF12345".p());
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"+1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            722
        );
        assign_hex_string(a, c"1234567890ABCDEF12344".p());
        b.assign_uint16(1);
        assign_hex_string(c, c"1234567890ABCDEF12345".p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"0",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            727
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4);
        assign_hex_string(b, c"ABCDEF12345".p());
        assign_hex_string(c, c"1234567890ABCDEF12345".p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"0",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            733
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4);
        assign_hex_string(b, c"ABCDEF12344".p());
        assign_hex_string(c, c"1234567890ABCDEF12345".p());
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"-1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            739
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4);
        assign_hex_string(b, c"ABCDEF12346".p());
        assign_hex_string(c, c"1234567890ABCDEF12345".p());
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            745
        );
        assign_hex_string(a, c"1234567891".p());
        a.shift_left(11 * 4);
        assign_hex_string(b, c"ABCDEF12345".p());
        assign_hex_string(c, c"1234567890ABCDEF12345".p());
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            751
        );
        assign_hex_string(a, c"1234567889".p());
        a.shift_left(11 * 4);
        assign_hex_string(b, c"ABCDEF12345".p());
        assign_hex_string(c, c"1234567890ABCDEF12345".p());
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"-1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            757
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12345".p());
        b.shift_left(32);
        assign_hex_string(c, c"1234567890ABCDEF12345".p());
        c.shift_left(32);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"0",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            765
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12344".p());
        b.shift_left(32);
        assign_hex_string(c, c"1234567890ABCDEF12345".p());
        c.shift_left(32);
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"-1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            773
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12346".p());
        b.shift_left(32);
        assign_hex_string(c, c"1234567890ABCDEF12345".p());
        c.shift_left(32);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            781
        );
        assign_hex_string(a, c"1234567891".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12345".p());
        b.shift_left(32);
        assign_hex_string(c, c"1234567890ABCDEF12345".p());
        c.shift_left(32);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            789
        );
        assign_hex_string(a, c"1234567889".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12345".p());
        b.shift_left(32);
        assign_hex_string(c, c"1234567890ABCDEF12345".p());
        c.shift_left(32);
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"-1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            797
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12345".p());
        b.shift_left(32);
        assign_hex_string(c, c"1234567890ABCDEF1234500000000".p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"0",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            804
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12344".p());
        b.shift_left(32);
        assign_hex_string(c, c"1234567890ABCDEF1234500000000".p());
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"-1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            811
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12346".p());
        b.shift_left(32);
        assign_hex_string(c, c"1234567890ABCDEF1234500000000".p());
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            818
        );
        assign_hex_string(a, c"1234567891".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12345".p());
        b.shift_left(32);
        assign_hex_string(c, c"1234567890ABCDEF1234500000000".p());
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            825
        );
        assign_hex_string(a, c"1234567889".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12345".p());
        b.shift_left(32);
        assign_hex_string(c, c"1234567890ABCDEF1234500000000".p());
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"-1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            832
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12345".p());
        assign_hex_string(c, c"123456789000000000ABCDEF12345".p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"0",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            838
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12346".p());
        assign_hex_string(c, c"123456789000000000ABCDEF12345".p());
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            844
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12344".p());
        assign_hex_string(c, c"123456789000000000ABCDEF12345".p());
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"-1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            850
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12345".p());
        b.shift_left(16);
        assign_hex_string(c, c"12345678900000ABCDEF123450000".p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"0",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            857
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12344".p());
        b.shift_left(16);
        assign_hex_string(c, c"12345678900000ABCDEF123450000".p());
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"-1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            864
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12345".p());
        b.shift_left(16);
        assign_hex_string(c, c"12345678900000ABCDEF123450001".p());
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"-1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            871
        );
        assign_hex_string(a, c"1234567890".p());
        a.shift_left(11 * 4 + 32);
        assign_hex_string(b, c"ABCDEF12346".p());
        b.shift_left(16);
        assign_hex_string(c, c"12345678900000ABCDEF123450000".p());
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut Bignum::plus_compare(a, b, c)),
            i32,
            i32,
            c"+1",
            c"Bignum::PlusCompare(a, b, c)",
            c"../../test/unittests/base/bignum-unittest.cc",
            878
        );
    }
}

pub static BIGNUM_TEST_PLUS_COMPARE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bignum_test_plus_compare_test_test_info() {
    *BIGNUM_TEST_PLUS_COMPARE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BignumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PlusCompare".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bignum-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    695,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                695,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                695,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBignumTestPlusCompareTest>(
                    TestFactoryImpl::<BignumTestPlusCompareTest>::new_bignum_test_plus_compare_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BignumTestPlusCompareTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_TEST_PLUS_COMPARE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTestPlusCompareTestVtable {
    pub destroy: unsafe fn(*mut BignumTestPlusCompareTest),
    pub delete: unsafe fn(*mut BignumTestPlusCompareTest),
    pub set_up: unsafe fn(*mut BignumTestPlusCompareTest),
    pub tear_down: unsafe fn(*mut BignumTestPlusCompareTest),
    pub test_body: unsafe fn(*mut BignumTestPlusCompareTest),
    pub setup: unsafe fn(*mut BignumTestPlusCompareTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_TEST_PLUS_COMPARE_TEST_VTABLE: rt::Const<(rt::VTable<BignumTestPlusCompareTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BignumTestPlusCompareTestVtable {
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
pub struct BignumTestSquareTest {
    pub base: Test,
}

rt::derives!(BignumTestSquareTest, base: Test);

impl BignumTestSquareTest {
    pub unsafe fn test_body(&self) {
        rt::local!(bignum = Bignum::construct());
        rt::local!(buffer, [i8; BUFFER_SIZE as usize]);
        bignum.assign_uint16(1);
        bignum.square();
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            887
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            888
        );
        bignum.assign_uint16(2);
        bignum.square();
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            892
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"4".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"4\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            893
        );
        bignum.assign_uint16(10);
        bignum.square();
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            897
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"64".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"64\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            898
        );
        assign_hex_string(bignum, c"FFFFFFF".p());
        bignum.square();
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            902
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFE0000001".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFE0000001\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            903
        );
        assign_hex_string(bignum, c"FFFFFFFFFFFFFF".p());
        bignum.square();
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            907
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"FFFFFFFFFFFFFE00000000000001".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"FFFFFFFFFFFFFE00000000000001\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            908
        );
    }
}

pub static BIGNUM_TEST_SQUARE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bignum_test_square_test_test_info() {
    *BIGNUM_TEST_SQUARE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BignumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Square".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bignum-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    881,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                881,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                881,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBignumTestSquareTest>(
                    TestFactoryImpl::<BignumTestSquareTest>::new_bignum_test_square_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BignumTestSquareTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_TEST_SQUARE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTestSquareTestVtable {
    pub destroy: unsafe fn(*mut BignumTestSquareTest),
    pub delete: unsafe fn(*mut BignumTestSquareTest),
    pub set_up: unsafe fn(*mut BignumTestSquareTest),
    pub tear_down: unsafe fn(*mut BignumTestSquareTest),
    pub test_body: unsafe fn(*mut BignumTestSquareTest),
    pub setup: unsafe fn(*mut BignumTestSquareTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_TEST_SQUARE_TEST_VTABLE: rt::Const<(rt::VTable<BignumTestSquareTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BignumTestSquareTestVtable {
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
pub struct BignumTestAssignPowerUInt16Test {
    pub base: Test,
}

rt::derives!(BignumTestAssignPowerUInt16Test, base: Test);

impl BignumTestAssignPowerUInt16Test {
    pub unsafe fn test_body(&self) {
        rt::local!(bignum = Bignum::construct());
        rt::local!(buffer, [i8; BUFFER_SIZE as usize]);
        bignum.assign_power_uint16(1, 0);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            916
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            917
        );
        bignum.assign_power_uint16(1, 1);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            920
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            921
        );
        bignum.assign_power_uint16(1, 2);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            924
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            925
        );
        bignum.assign_power_uint16(2, 0);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            928
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            929
        );
        bignum.assign_power_uint16(2, 1);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            932
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"2".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"2\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            933
        );
        bignum.assign_power_uint16(2, 2);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            936
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"4".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"4\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            937
        );
        bignum.assign_power_uint16(16, 1);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            940
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            941
        );
        bignum.assign_power_uint16(16, 2);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            944
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"100".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"100\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            945
        );
        bignum.assign_power_uint16(16, 5);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            948
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"100000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"100000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            949
        );
        bignum.assign_power_uint16(16, 8);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            952
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"100000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"100000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            953
        );
        bignum.assign_power_uint16(16, 16);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            956
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            957
        );
        bignum.assign_power_uint16(16, 30);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            960
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1000000000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1000000000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            961
        );
        bignum.assign_power_uint16(10, 0);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            964
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            965
        );
        bignum.assign_power_uint16(10, 1);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            968
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"A".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"A\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            969
        );
        bignum.assign_power_uint16(10, 2);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            972
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"64".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"64\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            973
        );
        bignum.assign_power_uint16(10, 5);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            976
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"186A0".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"186A0\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            977
        );
        bignum.assign_power_uint16(10, 8);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            980
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"5F5E100".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"5F5E100\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            981
        );
        bignum.assign_power_uint16(10, 16);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            984
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"2386F26FC10000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"2386F26FC10000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            985
        );
        bignum.assign_power_uint16(10, 30);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            988
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"C9F2C9CD04674EDEA40000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"C9F2C9CD04674EDEA40000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            989
        );
        bignum.assign_power_uint16(10, 31);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            992
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"7E37BE2022C0914B2680000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"7E37BE2022C0914B2680000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            993
        );
        bignum.assign_power_uint16(2, 0);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            996
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            997
        );
        bignum.assign_power_uint16(2, 100);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            1000
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"10000000000000000000000000".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"10000000000000000000000000\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            1001
        );
        bignum.assign_power_uint16(17, 0);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            1004
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp(c"1".as_ptr(), buffer.raw() as *const i8)),
            i32,
            i32,
            c"0",
            c"strcmp(\"1\", buffer)",
            c"../../test/unittests/base/bignum-unittest.cc",
            1005
        );
        bignum.assign_power_uint16(17, 99);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            1008
        );
        expect_eq!(Ptr::to(&mut 0), Ptr::to(&mut strcmp(c"1942BB9853FAD924A3D4DD92B89B940E0207BEF05DB9C26BC1B75780BE0C5A2C2990E02A681224F34ED68558CE4C6E33760931".as_ptr(), buffer.raw() as *const i8)), i32, i32, c"0", c"strcmp(\"1942BB9853FAD924A3D4DD92B89B940E0207BEF05DB9C26BC1B757\" \"80BE0C5A2C2990E02A681224F34ED68558CE4C6E33760931\", buffer)", c"../../test/unittests/base/bignum-unittest.cc", 1011);
        bignum.assign_power_uint16(0xFFFF, 99);
        expect_true!(
            bignum.to_hex_string(buffer.cast(), BUFFER_SIZE),
            c"../../test/unittests/base/bignum-unittest.cc",
            c"bignum.ToHexString(buffer, kBufferSize)",
            1014
        );
        expect_eq_2!(Ptr::to(&mut 0), Ptr::to(&mut strcmp(c"FF9D12F09B886C54E77E7439C7D2DED2D34F669654C0C2B6B8C2882505A2211D0E3DC9A61831349EAE674B11D56E3049D7BD79DAAD6C9FA2BA528E3A794299F2EE9146A324DAFE3E88967A0358233B543E233E575B9DD4E3AA7942146426C328FF55BFD5C45E0901B1629260AF9AE2F310C550959FAF305C30116D537D80CF6EBDBC15C5694062AF1AC3D956D0A41B7E1B79FF11E21D83387A1CE1F5882B31E4B5D8DE415BDBE6854466DF343362267A7E8833119D31D02E18DB5B0E8F6A64B0ED0D0062FFFF".as_ptr(), buffer.raw() as *const i8)), i32, i32, c"0", c"strcmp(\"FF9D12F09B886C54E77E7439C7D2DED2D34F669654C0C2B6B8C288250\" \"5A2211D0E3DC9A61831349EAE674B11D56E3049D7BD79DAAD6C9FA2BA\" \"528E3A794299F2EE9146A324DAFE3E88967A0358233B543E233E575B9\" \"DD4E3AA7942146426C328FF55BFD5C45E0901B1629260AF9AE2F310C5\" \"50959FAF305C30116D537D80CF6EBDBC15C5694062AF1AC3D956D0A41\" \"B7E1B79FF11E21D83387A1CE1F5882B31E4B5D8DE415BDBE6854466DF\" \"343362267A7E8833119D31D02E18DB5B0E8F6A64B0ED0D0062FFFF\", buffer)", c"../../test/unittests/base/bignum-unittest.cc", 1023);
    }
}

pub static BIGNUM_TEST_ASSIGN_POWER_UINT16_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bignum_test_assign_power_uint16_test_test_info() {
    *BIGNUM_TEST_ASSIGN_POWER_UINT16_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BignumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AssignPowerUInt16".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bignum-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    911,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                911,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bignum-unittest.cc".p(),
                911,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBignumTestAssignPowerUInt16Test>(
                    TestFactoryImpl::<BignumTestAssignPowerUInt16Test>::new_bignum_test_assign_power_uint16_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BignumTestAssignPowerUInt16Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_TEST_ASSIGN_POWER_UINT16_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumTestAssignPowerUInt16TestVtable {
    pub destroy: unsafe fn(*mut BignumTestAssignPowerUInt16Test),
    pub delete: unsafe fn(*mut BignumTestAssignPowerUInt16Test),
    pub set_up: unsafe fn(*mut BignumTestAssignPowerUInt16Test),
    pub tear_down: unsafe fn(*mut BignumTestAssignPowerUInt16Test),
    pub test_body: unsafe fn(*mut BignumTestAssignPowerUInt16Test),
    pub setup: unsafe fn(*mut BignumTestAssignPowerUInt16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_TEST_ASSIGN_POWER_UINT16_TEST_VTABLE: rt::Const<
    (rt::VTable<BignumTestAssignPowerUInt16TestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BignumTestAssignPowerUInt16TestVtable {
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
