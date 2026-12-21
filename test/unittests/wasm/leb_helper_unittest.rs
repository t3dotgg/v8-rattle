// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/leb-helper-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrLEBHelperTestSizeofI32vTest, UniquePtrLEBHelperTestSizeofU32vTest,
    UniquePtrLEBHelperTestWriteAndDecodeI32vTest, UniquePtrLEBHelperTestWriteAndDecodeI64vTest,
    UniquePtrLEBHelperTestWriteAndDecodeU32vTest, UniquePtrLEBHelperTestWriteAndDecodeU64vTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::macros::bit_cast;
use crate::src::wasm::decoder::{Decoder, DecoderNoName, NoValidationTag};
use crate::src::wasm::leb_helper::LEBHelper;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_leb_helper_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest {
    pub base: TestWithZone,
}

rt::derives!(LEBHelperTest, base: TestWithZone);

impl LEBHelperTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LEB_HELPER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTestVtable {
    pub destroy: unsafe fn(*mut LEBHelperTest),
    pub delete: unsafe fn(*mut LEBHelperTest),
    pub set_up: unsafe fn(*mut LEBHelperTest),
    pub tear_down: unsafe fn(*mut LEBHelperTest),
    pub test_body: unsafe fn(*mut LEBHelperTest),
    pub setup: unsafe fn(*mut LEBHelperTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LEB_HELPER_TEST_VTABLE: rt::Const<(rt::VTable<LEBHelperTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LEBHelperTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTestSizeofU32vTest {
    pub base: LEBHelperTest,
}

rt::derives!(LEBHelperTestSizeofU32vTest, base: LEBHelperTest);

impl LEBHelperTestSizeofU32vTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut LEBHelper::sizeof_u32v(0)),
            u32,
            usize,
            c"1u",
            c"LEBHelper::sizeof_u32v(0)",
            c"../../test/unittests/wasm/leb-helper-unittest.cc",
            18
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut LEBHelper::sizeof_u32v(1)),
            u32,
            usize,
            c"1u",
            c"LEBHelper::sizeof_u32v(1)",
            c"../../test/unittests/wasm/leb-helper-unittest.cc",
            19
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut LEBHelper::sizeof_u32v(3)),
            u32,
            usize,
            c"1u",
            c"LEBHelper::sizeof_u32v(3)",
            c"../../test/unittests/wasm/leb-helper-unittest.cc",
            20
        );
        for i in 4..128u32 {
            expect_eq_2!(
                Ptr::to(&mut 1),
                Ptr::to(&mut LEBHelper::sizeof_u32v(i as usize)),
                u32,
                usize,
                c"1u",
                c"LEBHelper::sizeof_u32v(i)",
                c"../../test/unittests/wasm/leb-helper-unittest.cc",
                23
            );
        }
        for i in 1 << 7..1u32 << 9 {
            expect_eq_2!(
                Ptr::to(&mut 2),
                Ptr::to(&mut LEBHelper::sizeof_u32v(i as usize)),
                u32,
                usize,
                c"2u",
                c"LEBHelper::sizeof_u32v(i)",
                c"../../test/unittests/wasm/leb-helper-unittest.cc",
                27
            );
        }
        let mut i: u32 = 1 << 14;
        while i < 1 << 16 {
            {
                expect_eq_2!(
                    Ptr::to(&mut 3),
                    Ptr::to(&mut LEBHelper::sizeof_u32v(i as usize)),
                    u32,
                    usize,
                    c"3u",
                    c"LEBHelper::sizeof_u32v(i)",
                    c"../../test/unittests/wasm/leb-helper-unittest.cc",
                    31
                );
            }
            i += 33;
        }
        let mut i: u32 = 1 << 21;
        while i < 1 << 24 {
            {
                expect_eq_2!(
                    Ptr::to(&mut 4),
                    Ptr::to(&mut LEBHelper::sizeof_u32v(i as usize)),
                    u32,
                    usize,
                    c"4u",
                    c"LEBHelper::sizeof_u32v(i)",
                    c"../../test/unittests/wasm/leb-helper-unittest.cc",
                    35
                );
            }
            i += 33999;
        }
        let mut i: u32 = 1 << 28;
        while i < 1 << 31 {
            {
                expect_eq_2!(
                    Ptr::to(&mut 5),
                    Ptr::to(&mut LEBHelper::sizeof_u32v(i as usize)),
                    u32,
                    usize,
                    c"5u",
                    c"LEBHelper::sizeof_u32v(i)",
                    c"../../test/unittests/wasm/leb-helper-unittest.cc",
                    39
                );
            }
            i += 33997779;
        }
        expect_eq_2!(
            Ptr::to(&mut 5),
            Ptr::to(&mut LEBHelper::sizeof_u32v(0xFFFFFFFF)),
            u32,
            usize,
            c"5u",
            c"LEBHelper::sizeof_u32v(0xFFFFFFFF)",
            c"../../test/unittests/wasm/leb-helper-unittest.cc",
            42
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LEBHelperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"sizeof_u32v".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    17,
                ))
                .0,
            ),
            get_type_id_leb_helper_test(),
            SuiteApiResolver::<LEBHelperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".p(),
                17,
            ),
            SuiteApiResolver::<LEBHelperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".p(),
                17,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLEBHelperTestSizeofU32vTest>(
                    TestFactoryImpl::<LEBHelperTestSizeofU32vTest>::new_leb_helper_test_sizeof_u32v_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LEBHelperTestSizeofU32vTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LEBHelperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LEB_HELPER_TEST_SIZEOF_U32V_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LEBHelperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTestSizeofU32vTestVtable {
    pub destroy: unsafe fn(*mut LEBHelperTestSizeofU32vTest),
    pub delete: unsafe fn(*mut LEBHelperTestSizeofU32vTest),
    pub set_up: unsafe fn(*mut LEBHelperTestSizeofU32vTest),
    pub tear_down: unsafe fn(*mut LEBHelperTestSizeofU32vTest),
    pub test_body: unsafe fn(*mut LEBHelperTestSizeofU32vTest),
    pub setup: unsafe fn(*mut LEBHelperTestSizeofU32vTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LEB_HELPER_TEST_SIZEOF_U32V_TEST_VTABLE: rt::Const<(rt::VTable<LEBHelperTestSizeofU32vTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LEBHelperTestSizeofU32vTestVtable {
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
pub struct LEBHelperTestSizeofI32vTest {
    pub base: LEBHelperTest,
}

rt::derives!(LEBHelperTestSizeofI32vTest, base: LEBHelperTest);

impl LEBHelperTestSizeofI32vTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut LEBHelper::sizeof_i32v(0)),
            u32,
            usize,
            c"1u",
            c"LEBHelper::sizeof_i32v(0)",
            c"../../test/unittests/wasm/leb-helper-unittest.cc",
            46
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut LEBHelper::sizeof_i32v(1)),
            u32,
            usize,
            c"1u",
            c"LEBHelper::sizeof_i32v(1)",
            c"../../test/unittests/wasm/leb-helper-unittest.cc",
            47
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut LEBHelper::sizeof_i32v(3)),
            u32,
            usize,
            c"1u",
            c"LEBHelper::sizeof_i32v(3)",
            c"../../test/unittests/wasm/leb-helper-unittest.cc",
            48
        );
        for i in 0..1i32 << 6 {
            expect_eq_2!(
                Ptr::to(&mut 1),
                Ptr::to(&mut LEBHelper::sizeof_i32v(i)),
                u32,
                usize,
                c"1u",
                c"LEBHelper::sizeof_i32v(i)",
                c"../../test/unittests/wasm/leb-helper-unittest.cc",
                51
            );
        }
        for i in 1 << 6..1i32 << 8 {
            expect_eq_2!(
                Ptr::to(&mut 2),
                Ptr::to(&mut LEBHelper::sizeof_i32v(i)),
                u32,
                usize,
                c"2u",
                c"LEBHelper::sizeof_i32v(i)",
                c"../../test/unittests/wasm/leb-helper-unittest.cc",
                55
            );
        }
        let mut i: i32 = 1 << 13;
        while i < 1 << 15 {
            {
                expect_eq_2!(
                    Ptr::to(&mut 3),
                    Ptr::to(&mut LEBHelper::sizeof_i32v(i)),
                    u32,
                    usize,
                    c"3u",
                    c"LEBHelper::sizeof_i32v(i)",
                    c"../../test/unittests/wasm/leb-helper-unittest.cc",
                    59
                );
            }
            i += 31;
        }
        let mut i: i32 = 1 << 20;
        while i < 1 << 22 {
            {
                expect_eq_2!(
                    Ptr::to(&mut 4),
                    Ptr::to(&mut LEBHelper::sizeof_i32v(i)),
                    u32,
                    usize,
                    c"4u",
                    c"LEBHelper::sizeof_i32v(i)",
                    c"../../test/unittests/wasm/leb-helper-unittest.cc",
                    63
                );
            }
            i += 31991;
        }
        let mut i: i32 = 1 << 27;
        while i < 1 << 29 {
            {
                expect_eq_2!(
                    Ptr::to(&mut 5),
                    Ptr::to(&mut LEBHelper::sizeof_i32v(i)),
                    u32,
                    usize,
                    c"5u",
                    c"LEBHelper::sizeof_i32v(i)",
                    c"../../test/unittests/wasm/leb-helper-unittest.cc",
                    67
                );
            }
            i += 3199893;
        }
        let mut i: i32 = -(1 << 6);
        while i <= 0 {
            {
                expect_eq_2!(
                    Ptr::to(&mut 1),
                    Ptr::to(&mut LEBHelper::sizeof_i32v(i)),
                    u32,
                    usize,
                    c"1u",
                    c"LEBHelper::sizeof_i32v(i)",
                    c"../../test/unittests/wasm/leb-helper-unittest.cc",
                    71
                );
            }
            i += 1;
        }
        for i in -(1 << 13)..-(1i32 << 6) {
            expect_eq_2!(
                Ptr::to(&mut 2),
                Ptr::to(&mut LEBHelper::sizeof_i32v(i)),
                u32,
                usize,
                c"2u",
                c"LEBHelper::sizeof_i32v(i)",
                c"../../test/unittests/wasm/leb-helper-unittest.cc",
                75
            );
        }
        let mut i: i32 = -(1 << 20);
        while i < -(1 << 18) {
            {
                expect_eq_2!(
                    Ptr::to(&mut 3),
                    Ptr::to(&mut LEBHelper::sizeof_i32v(i)),
                    u32,
                    usize,
                    c"3u",
                    c"LEBHelper::sizeof_i32v(i)",
                    c"../../test/unittests/wasm/leb-helper-unittest.cc",
                    79
                );
            }
            i += 11;
        }
        let mut i: i32 = -(1 << 27);
        while i < -(1 << 25) {
            {
                expect_eq_2!(
                    Ptr::to(&mut 4),
                    Ptr::to(&mut LEBHelper::sizeof_i32v(i)),
                    u32,
                    usize,
                    c"4u",
                    c"LEBHelper::sizeof_i32v(i)",
                    c"../../test/unittests/wasm/leb-helper-unittest.cc",
                    83
                );
            }
            i += 11999;
        }
        let mut i: i32 = -(1 << 30);
        while i < -(1 << 28) {
            {
                expect_eq_2!(
                    Ptr::to(&mut 5),
                    Ptr::to(&mut LEBHelper::sizeof_i32v(i)),
                    u32,
                    usize,
                    c"5u",
                    c"LEBHelper::sizeof_i32v(i)",
                    c"../../test/unittests/wasm/leb-helper-unittest.cc",
                    87
                );
            }
            i += 1199999;
        }
    }
}

pub static LEB_HELPER_TEST_SIZEOF_I32V_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_leb_helper_test_sizeof_i32v_test_test_info() {
    *LEB_HELPER_TEST_SIZEOF_I32V_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LEBHelperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"sizeof_i32v".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    45,
                ))
                .0,
            ),
            get_type_id_leb_helper_test(),
            SuiteApiResolver::<LEBHelperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".p(),
                45,
            ),
            SuiteApiResolver::<LEBHelperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".p(),
                45,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLEBHelperTestSizeofI32vTest>(
                    TestFactoryImpl::<LEBHelperTestSizeofI32vTest>::new_leb_helper_test_sizeof_i32v_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LEBHelperTestSizeofI32vTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LEBHelperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LEB_HELPER_TEST_SIZEOF_I32V_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LEBHelperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTestSizeofI32vTestVtable {
    pub destroy: unsafe fn(*mut LEBHelperTestSizeofI32vTest),
    pub delete: unsafe fn(*mut LEBHelperTestSizeofI32vTest),
    pub set_up: unsafe fn(*mut LEBHelperTestSizeofI32vTest),
    pub tear_down: unsafe fn(*mut LEBHelperTestSizeofI32vTest),
    pub test_body: unsafe fn(*mut LEBHelperTestSizeofI32vTest),
    pub setup: unsafe fn(*mut LEBHelperTestSizeofI32vTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LEB_HELPER_TEST_SIZEOF_I32V_TEST_VTABLE: rt::Const<(rt::VTable<LEBHelperTestSizeofI32vTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LEBHelperTestSizeofI32vTestVtable {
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

pub unsafe fn check_encode_decode_i32v(val: i32) {
    let mut ptr = CHECK_ENCODE_DECODE_I32V_BUFFER.p().cast::<u8>();
    LEBHelper::write_i32v(ptr.p(), val);
    rt::scoped!(
        Decoder,
        decoder = Decoder::with_start(
            CHECK_ENCODE_DECODE_I32V_BUFFER.p().cast(),
            CHECK_ENCODE_DECODE_I32V_BUFFER.p().cast::<u8>().offset(CHECK_ENCODE_DECODE_I32V_SIZE as isize),
            0
        )
    );
    let result = decoder
        .read_i32v::<NoValidationTag, _>(
            CHECK_ENCODE_DECODE_I32V_BUFFER.p().cast(),
            DecoderNoName::new(c"signed LEB32".p()),
        )
        .first;
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"val".p(), c"result".p(), val.p(), result.p()));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/wasm/leb-helper-unittest.cc".p(),
                103,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub static CHECK_ENCODE_DECODE_I32V_BUFFER: rt::Global<[u8; CHECK_ENCODE_DECODE_I32V_SIZE as usize]> =
    rt::Global::zeroed();

pub const CHECK_ENCODE_DECODE_I32V_SIZE: i32 = 16;

pub unsafe fn check_encode_decode_u32v(val: u32) {
    let mut ptr = CHECK_ENCODE_DECODE_U32V_BUFFER.p().cast::<u8>();
    LEBHelper::write_u32v(ptr.p(), val);
    rt::scoped!(
        Decoder,
        decoder = Decoder::with_start(
            CHECK_ENCODE_DECODE_U32V_BUFFER.p().cast(),
            CHECK_ENCODE_DECODE_U32V_BUFFER.p().cast::<u8>().offset(CHECK_ENCODE_DECODE_U32V_SIZE as isize),
            0
        )
    );
    let result = decoder
        .read_u32v::<NoValidationTag, _>(CHECK_ENCODE_DECODE_U32V_BUFFER.p().cast(), DecoderNoName::new(c"LEB32".p()))
        .first;
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"val".p(), c"result".p(), val.p(), result.p()));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/wasm/leb-helper-unittest.cc".p(),
                104,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub static CHECK_ENCODE_DECODE_U32V_BUFFER: rt::Global<[u8; CHECK_ENCODE_DECODE_U32V_SIZE as usize]> =
    rt::Global::zeroed();

pub const CHECK_ENCODE_DECODE_U32V_SIZE: i32 = 16;

pub unsafe fn check_encode_decode_i64v(val: isize) {
    let mut ptr = CHECK_ENCODE_DECODE_I64V_BUFFER.p().cast::<u8>();
    LEBHelper::write_i64v(ptr.p(), val);
    rt::scoped!(
        Decoder,
        decoder = Decoder::with_start(
            CHECK_ENCODE_DECODE_I64V_BUFFER.p().cast(),
            CHECK_ENCODE_DECODE_I64V_BUFFER.p().cast::<u8>().offset(CHECK_ENCODE_DECODE_I64V_SIZE as isize),
            0
        )
    );
    let result = decoder
        .read_i64v::<NoValidationTag, _>(
            CHECK_ENCODE_DECODE_I64V_BUFFER.p().cast(),
            DecoderNoName::new(c"signed LEB64".p()),
        )
        .first;
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"val".p(), c"result".p(), val, result));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/wasm/leb-helper-unittest.cc".p(),
                105,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub static CHECK_ENCODE_DECODE_I64V_BUFFER: rt::Global<[u8; CHECK_ENCODE_DECODE_I64V_SIZE as usize]> =
    rt::Global::zeroed();

pub const CHECK_ENCODE_DECODE_I64V_SIZE: i32 = 16;

pub unsafe fn check_encode_decode_u64v(val: usize) {
    let mut ptr = CHECK_ENCODE_DECODE_U64V_BUFFER.p().cast::<u8>();
    LEBHelper::write_u64v(ptr.p(), val);
    rt::scoped!(
        Decoder,
        decoder = Decoder::with_start(
            CHECK_ENCODE_DECODE_U64V_BUFFER.p().cast(),
            CHECK_ENCODE_DECODE_U64V_BUFFER.p().cast::<u8>().offset(CHECK_ENCODE_DECODE_U64V_SIZE as isize),
            0
        )
    );
    let result = decoder
        .read_u64v::<NoValidationTag, _>(CHECK_ENCODE_DECODE_U64V_BUFFER.p().cast(), DecoderNoName::new(c"LEB64".p()))
        .first;
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"val".p(), c"result".p(), val.p(), result.p()));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/wasm/leb-helper-unittest.cc".p(),
                106,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub static CHECK_ENCODE_DECODE_U64V_BUFFER: rt::Global<[u8; CHECK_ENCODE_DECODE_U64V_SIZE as usize]> =
    rt::Global::zeroed();

pub const CHECK_ENCODE_DECODE_U64V_SIZE: i32 = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTestWriteAndDecodeU32vTest {
    pub base: LEBHelperTest,
}

rt::derives!(LEBHelperTestWriteAndDecodeU32vTest, base: LEBHelperTest);

impl LEBHelperTestWriteAndDecodeU32vTest {
    pub unsafe fn test_body(&self) {
        check_encode_decode_u32v(0);
        check_encode_decode_u32v(1);
        check_encode_decode_u32v(5);
        check_encode_decode_u32v(99);
        check_encode_decode_u32v(298);
        check_encode_decode_u32v(87348723);
        check_encode_decode_u32v(77777);
        let mut val: u32 = 0x3A;
        while val != 0 {
            check_encode_decode_u32v(val);
            val = val << 1;
        }
    }
}

pub static LEB_HELPER_TEST_WRITE_AND_DECODE_U32V_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_leb_helper_test_write_and_decode_u32v_test_test_info() {
    *LEB_HELPER_TEST_WRITE_AND_DECODE_U32V_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LEBHelperTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteAndDecode_u32v".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/leb-helper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 110)).0), get_type_id_leb_helper_test(), SuiteApiResolver::<LEBHelperTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/leb-helper-unittest.cc".p(), 110), SuiteApiResolver::<LEBHelperTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/leb-helper-unittest.cc".p(), 110), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLEBHelperTestWriteAndDecodeU32vTest>(TestFactoryImpl::<LEBHelperTestWriteAndDecodeU32vTest>::new_leb_helper_test_write_and_decode_u32v_test())).0).release().cast())
    };
}

impl LEBHelperTestWriteAndDecodeU32vTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LEBHelperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LEB_HELPER_TEST_WRITE_AND_DECODE_U32V_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LEBHelperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTestWriteAndDecodeU32vTestVtable {
    pub destroy: unsafe fn(*mut LEBHelperTestWriteAndDecodeU32vTest),
    pub delete: unsafe fn(*mut LEBHelperTestWriteAndDecodeU32vTest),
    pub set_up: unsafe fn(*mut LEBHelperTestWriteAndDecodeU32vTest),
    pub tear_down: unsafe fn(*mut LEBHelperTestWriteAndDecodeU32vTest),
    pub test_body: unsafe fn(*mut LEBHelperTestWriteAndDecodeU32vTest),
    pub setup: unsafe fn(*mut LEBHelperTestWriteAndDecodeU32vTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LEB_HELPER_TEST_WRITE_AND_DECODE_U32V_TEST_VTABLE: rt::Const<(
    rt::VTable<LEBHelperTestWriteAndDecodeU32vTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LEBHelperTestWriteAndDecodeU32vTestVtable {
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
pub struct LEBHelperTestWriteAndDecodeI32vTest {
    pub base: LEBHelperTest,
}

rt::derives!(LEBHelperTestWriteAndDecodeI32vTest, base: LEBHelperTest);

impl LEBHelperTestWriteAndDecodeI32vTest {
    pub unsafe fn test_body(&self) {
        check_encode_decode_i32v(0);
        check_encode_decode_i32v(1);
        check_encode_decode_i32v(5);
        check_encode_decode_i32v(99);
        check_encode_decode_i32v(298);
        check_encode_decode_i32v(87348723);
        check_encode_decode_i32v(77777);
        check_encode_decode_i32v(-2);
        check_encode_decode_i32v(-4);
        check_encode_decode_i32v(-59);
        check_encode_decode_i32v(-288);
        check_encode_decode_i32v(-12608);
        check_encode_decode_i32v(-87328723);
        check_encode_decode_i32v(-77377);
        let mut val: u32 = 0x3A;
        while val != 0 {
            check_encode_decode_i32v(bit_cast::<i32, _>(val.p()));
            val = val << 1;
        }
        let mut val: u32 = 0xFFFFFF3B;
        while val != 0 {
            check_encode_decode_i32v(bit_cast::<i32, _>(val.p()));
            val = val << 1;
        }
    }
}

pub static LEB_HELPER_TEST_WRITE_AND_DECODE_I32V_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_leb_helper_test_write_and_decode_i32v_test_test_info() {
    *LEB_HELPER_TEST_WRITE_AND_DECODE_I32V_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LEBHelperTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteAndDecode_i32v".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/leb-helper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 124)).0), get_type_id_leb_helper_test(), SuiteApiResolver::<LEBHelperTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/leb-helper-unittest.cc".p(), 124), SuiteApiResolver::<LEBHelperTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/leb-helper-unittest.cc".p(), 124), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLEBHelperTestWriteAndDecodeI32vTest>(TestFactoryImpl::<LEBHelperTestWriteAndDecodeI32vTest>::new_leb_helper_test_write_and_decode_i32v_test())).0).release().cast())
    };
}

impl LEBHelperTestWriteAndDecodeI32vTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LEBHelperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LEB_HELPER_TEST_WRITE_AND_DECODE_I32V_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LEBHelperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTestWriteAndDecodeI32vTestVtable {
    pub destroy: unsafe fn(*mut LEBHelperTestWriteAndDecodeI32vTest),
    pub delete: unsafe fn(*mut LEBHelperTestWriteAndDecodeI32vTest),
    pub set_up: unsafe fn(*mut LEBHelperTestWriteAndDecodeI32vTest),
    pub tear_down: unsafe fn(*mut LEBHelperTestWriteAndDecodeI32vTest),
    pub test_body: unsafe fn(*mut LEBHelperTestWriteAndDecodeI32vTest),
    pub setup: unsafe fn(*mut LEBHelperTestWriteAndDecodeI32vTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LEB_HELPER_TEST_WRITE_AND_DECODE_I32V_TEST_VTABLE: rt::Const<(
    rt::VTable<LEBHelperTestWriteAndDecodeI32vTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LEBHelperTestWriteAndDecodeI32vTestVtable {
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
pub struct LEBHelperTestWriteAndDecodeU64vTest {
    pub base: LEBHelperTest,
}

rt::derives!(LEBHelperTestWriteAndDecodeU64vTest, base: LEBHelperTest);

impl LEBHelperTestWriteAndDecodeU64vTest {
    pub unsafe fn test_body(&self) {
        check_encode_decode_u64v(0);
        check_encode_decode_u64v(1);
        check_encode_decode_u64v(5);
        check_encode_decode_u64v(99);
        check_encode_decode_u64v(298);
        check_encode_decode_u64v(87348723);
        check_encode_decode_u64v(77777);
        let mut val: usize = 0x3A;
        while val != 0 {
            check_encode_decode_u64v(val);
            val = val << 1;
        }
    }
}

pub static LEB_HELPER_TEST_WRITE_AND_DECODE_U64V_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_leb_helper_test_write_and_decode_u64v_test_test_info() {
    *LEB_HELPER_TEST_WRITE_AND_DECODE_U64V_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LEBHelperTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteAndDecode_u64v".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/leb-helper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 150)).0), get_type_id_leb_helper_test(), SuiteApiResolver::<LEBHelperTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/leb-helper-unittest.cc".p(), 150), SuiteApiResolver::<LEBHelperTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/leb-helper-unittest.cc".p(), 150), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLEBHelperTestWriteAndDecodeU64vTest>(TestFactoryImpl::<LEBHelperTestWriteAndDecodeU64vTest>::new_leb_helper_test_write_and_decode_u64v_test())).0).release().cast())
    };
}

impl LEBHelperTestWriteAndDecodeU64vTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LEBHelperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LEB_HELPER_TEST_WRITE_AND_DECODE_U64V_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LEBHelperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTestWriteAndDecodeU64vTestVtable {
    pub destroy: unsafe fn(*mut LEBHelperTestWriteAndDecodeU64vTest),
    pub delete: unsafe fn(*mut LEBHelperTestWriteAndDecodeU64vTest),
    pub set_up: unsafe fn(*mut LEBHelperTestWriteAndDecodeU64vTest),
    pub tear_down: unsafe fn(*mut LEBHelperTestWriteAndDecodeU64vTest),
    pub test_body: unsafe fn(*mut LEBHelperTestWriteAndDecodeU64vTest),
    pub setup: unsafe fn(*mut LEBHelperTestWriteAndDecodeU64vTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LEB_HELPER_TEST_WRITE_AND_DECODE_U64V_TEST_VTABLE: rt::Const<(
    rt::VTable<LEBHelperTestWriteAndDecodeU64vTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LEBHelperTestWriteAndDecodeU64vTestVtable {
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
pub struct LEBHelperTestWriteAndDecodeI64vTest {
    pub base: LEBHelperTest,
}

rt::derives!(LEBHelperTestWriteAndDecodeI64vTest, base: LEBHelperTest);

impl LEBHelperTestWriteAndDecodeI64vTest {
    pub unsafe fn test_body(&self) {
        check_encode_decode_i64v(0);
        check_encode_decode_i64v(1);
        check_encode_decode_i64v(5);
        check_encode_decode_i64v(99);
        check_encode_decode_i64v(298);
        check_encode_decode_i64v(87348723);
        check_encode_decode_i64v(77777);
        check_encode_decode_i64v(-2);
        check_encode_decode_i64v(-4);
        check_encode_decode_i64v(-59);
        check_encode_decode_i64v(-288);
        check_encode_decode_i64v(-87648723);
        check_encode_decode_i64v(-77377);
        let mut val: usize = 0x3A;
        while val != 0 {
            check_encode_decode_i64v(bit_cast::<isize, _>(val.p()));
            val = val << 1;
        }
        let mut val: usize = 0xFFFFFFFFFFFFFF3B;
        while val != 0 {
            check_encode_decode_i64v(bit_cast::<isize, _>(val.p()));
            val = val << 1;
        }
    }
}

pub static LEB_HELPER_TEST_WRITE_AND_DECODE_I64V_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_leb_helper_test_write_and_decode_i64v_test_test_info() {
    *LEB_HELPER_TEST_WRITE_AND_DECODE_I64V_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LEBHelperTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteAndDecode_i64v".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/leb-helper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 164)).0), get_type_id_leb_helper_test(), SuiteApiResolver::<LEBHelperTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/leb-helper-unittest.cc".p(), 164), SuiteApiResolver::<LEBHelperTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/leb-helper-unittest.cc".p(), 164), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLEBHelperTestWriteAndDecodeI64vTest>(TestFactoryImpl::<LEBHelperTestWriteAndDecodeI64vTest>::new_leb_helper_test_write_and_decode_i64v_test())).0).release().cast())
    };
}

impl LEBHelperTestWriteAndDecodeI64vTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LEBHelperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LEB_HELPER_TEST_WRITE_AND_DECODE_I64V_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LEBHelperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTestWriteAndDecodeI64vTestVtable {
    pub destroy: unsafe fn(*mut LEBHelperTestWriteAndDecodeI64vTest),
    pub delete: unsafe fn(*mut LEBHelperTestWriteAndDecodeI64vTest),
    pub set_up: unsafe fn(*mut LEBHelperTestWriteAndDecodeI64vTest),
    pub tear_down: unsafe fn(*mut LEBHelperTestWriteAndDecodeI64vTest),
    pub test_body: unsafe fn(*mut LEBHelperTestWriteAndDecodeI64vTest),
    pub setup: unsafe fn(*mut LEBHelperTestWriteAndDecodeI64vTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LEB_HELPER_TEST_WRITE_AND_DECODE_I64V_TEST_VTABLE: rt::Const<(
    rt::VTable<LEBHelperTestWriteAndDecodeI64vTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LEBHelperTestWriteAndDecodeI64vTestVtable {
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
