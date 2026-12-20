// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/leb-helper-unittest.cc

use crate::lib::memory::{
    UniquePtrLEBHelperTestSizeofI32vTest, UniquePtrLEBHelperTestSizeofU32vTest,
    UniquePtrLEBHelperTestWriteAndDecodeI32vTest, UniquePtrLEBHelperTestWriteAndDecodeI64vTest,
    UniquePtrLEBHelperTestWriteAndDecodeU32vTest, UniquePtrLEBHelperTestWriteAndDecodeU64vTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::macros::bit_cast;
use crate::src::wasm::decoder::{Decoder, DecoderNoName, NoValidationTag};
use crate::src::wasm::leb_helper::LEBHelper;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_leb_helper_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl LEBHelperTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const LEB_HELPER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    type_info: std::ptr::null(),
    slots: LEBHelperTestVtable {
        destroy: LEBHelperTest::destroy,
        delete: |p0| unsafe {
            LEBHelperTest::destroy(p0);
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
pub struct LEBHelperTestSizeofU32vTest {
    pub base: LEBHelperTest,
}

impl LEBHelperTestSizeofU32vTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LEBHelper::sizeof_u32v(0)".as_ptr(),
                &1,
                &LEBHelper::sizeof_u32v(0),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        18,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LEBHelper::sizeof_u32v(1)".as_ptr(),
                &1,
                &LEBHelper::sizeof_u32v(1),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        19,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LEBHelper::sizeof_u32v(3)".as_ptr(),
                &1,
                &LEBHelper::sizeof_u32v(3),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for i in 4..128u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"LEBHelper::sizeof_u32v(i)".as_ptr(),
                    &1,
                    &LEBHelper::sizeof_u32v(i as usize),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            23,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        for i in 1 << 7..1u32 << 9 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"2u".as_ptr(),
                    c"LEBHelper::sizeof_u32v(i)".as_ptr(),
                    &2,
                    &LEBHelper::sizeof_u32v(i as usize),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            27,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let mut i: u32 = 1 << 14;
        while i < 1 << 16 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"3u".as_ptr(),
                    c"LEBHelper::sizeof_u32v(i)".as_ptr(),
                    &3,
                    &LEBHelper::sizeof_u32v(i as usize),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            31,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 33;
        }
        let mut i: u32 = 1 << 21;
        while i < 1 << 24 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"4u".as_ptr(),
                    c"LEBHelper::sizeof_u32v(i)".as_ptr(),
                    &4,
                    &LEBHelper::sizeof_u32v(i as usize),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            35,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 33999;
        }
        let mut i: u32 = 1 << 28;
        while i < 1 << 31 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"5u".as_ptr(),
                    c"LEBHelper::sizeof_u32v(i)".as_ptr(),
                    &5,
                    &LEBHelper::sizeof_u32v(i as usize),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            39,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 33997779;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"LEBHelper::sizeof_u32v(0xFFFFFFFF)".as_ptr(),
                &5,
                &LEBHelper::sizeof_u32v(0xFFFFFFFF),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
        rt::temp!(t_4, UniquePtrLEBHelperTestSizeofU32vTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LEBHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"sizeof_u32v".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            get_type_id_leb_helper_test(),
            SuiteApiResolver::<LEBHelperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<LEBHelperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                17,
            ),
            UniquePtrLEBHelperTestSizeofU32vTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LEBHelperTestSizeofU32vTest>>(
                    TestFactoryImplVtable::<LEBHelperTestSizeofU32vTest>::new_leb_helper_test_sizeof_u32v_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LEBHelperTestSizeofU32vTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LEBHelperTest::construct(this as *mut LEBHelperTest);
        *(this as *mut *const rt::Table) =
            &raw const LEB_HELPER_TEST_SIZEOF_U32V_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LEBHelperTest::destroy(this as *mut LEBHelperTest); }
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
        type_info: std::ptr::null(),
        slots: LEBHelperTestSizeofU32vTestVtable {
            destroy: LEBHelperTestSizeofU32vTest::destroy,
            delete: |p0| unsafe {
                LEBHelperTestSizeofU32vTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LEBHelperTestSizeofU32vTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTestSizeofI32vTest {
    pub base: LEBHelperTest,
}

impl LEBHelperTestSizeofI32vTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LEBHelper::sizeof_i32v(0)".as_ptr(),
                &1,
                &LEBHelper::sizeof_i32v(0),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LEBHelper::sizeof_i32v(1)".as_ptr(),
                &1,
                &LEBHelper::sizeof_i32v(1),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LEBHelper::sizeof_i32v(3)".as_ptr(),
                &1,
                &LEBHelper::sizeof_i32v(3),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for i in 0..1i32 << 6 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &1,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        for i in 1 << 6..1i32 << 8 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"2u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &2,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            55,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let mut i: i32 = 1 << 13;
        while i < 1 << 15 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"3u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &3,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            59,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 31;
        }
        let mut i: i32 = 1 << 20;
        while i < 1 << 22 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"4u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &4,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            63,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 31991;
        }
        let mut i: i32 = 1 << 27;
        while i < 1 << 29 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"5u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &5,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            67,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 3199893;
        }
        let mut i: i32 = -(1 << 6);
        while i <= 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &1,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            71,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 1;
        }
        for i in -(1 << 13)..-(1i32 << 6) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"2u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &2,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            75,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let mut i: i32 = -(1 << 20);
        while i < -(1 << 18) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"3u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &3,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            79,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 11;
        }
        let mut i: i32 = -(1 << 27);
        while i < -(1 << 25) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"4u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &4,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            83,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 11999;
        }
        let mut i: i32 = -(1 << 30);
        while i < -(1 << 28) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"5u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &5,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            87,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 1199999;
        }
    }
}

pub static LEB_HELPER_TEST_SIZEOF_I32V_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_leb_helper_test_sizeof_i32v_test_test_info() {
    *LEB_HELPER_TEST_SIZEOF_I32V_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLEBHelperTestSizeofI32vTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LEBHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"sizeof_i32v".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            get_type_id_leb_helper_test(),
            SuiteApiResolver::<LEBHelperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver::<LEBHelperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                45,
            ),
            UniquePtrLEBHelperTestSizeofI32vTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LEBHelperTestSizeofI32vTest>>(
                    TestFactoryImplVtable::<LEBHelperTestSizeofI32vTest>::new_leb_helper_test_sizeof_i32v_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LEBHelperTestSizeofI32vTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LEBHelperTest::construct(this as *mut LEBHelperTest);
        *(this as *mut *const rt::Table) =
            &raw const LEB_HELPER_TEST_SIZEOF_I32V_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LEBHelperTest::destroy(this as *mut LEBHelperTest); }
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
        type_info: std::ptr::null(),
        slots: LEBHelperTestSizeofI32vTestVtable {
            destroy: LEBHelperTestSizeofI32vTest::destroy,
            delete: |p0| unsafe {
                LEBHelperTestSizeofI32vTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LEBHelperTestSizeofI32vTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn check_encode_decode_i32v(val: i32) {
    let mut ptr = CHECK_ENCODE_DECODE_I32V_BUFFER.p() as *mut u8;
    LEBHelper::write_i32v(&raw mut ptr, val);
    rt::object!(
        decoder = Decoder::construct_with_start(
            CHECK_ENCODE_DECODE_I32V_BUFFER.p() as *const u8,
            (CHECK_ENCODE_DECODE_I32V_BUFFER.p() as *mut u8).offset(CHECK_ENCODE_DECODE_I32V_SIZE as isize),
            0
        )
    );
    let result = Decoder::read_i32v::<DecoderNoName, NoValidationTag>(
        decoder,
        CHECK_ENCODE_DECODE_I32V_BUFFER.p() as *const u8,
        DecoderNoName::new(c"signed LEB32".as_ptr()),
    )
    .first;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, i32>(
            &raw mut gtest_ar,
            c"val".as_ptr(),
            c"result".as_ptr(),
            &raw const val,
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
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    103,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub static CHECK_ENCODE_DECODE_I32V_BUFFER: rt::Global<[u8; CHECK_ENCODE_DECODE_I32V_SIZE as usize]> =
    rt::Global::zeroed();

pub const CHECK_ENCODE_DECODE_I32V_SIZE: i32 = 16;

pub unsafe fn check_encode_decode_u32v(val: u32) {
    let mut ptr = CHECK_ENCODE_DECODE_U32V_BUFFER.p() as *mut u8;
    LEBHelper::write_u32v(&raw mut ptr, val);
    rt::object!(
        decoder = Decoder::construct_with_start(
            CHECK_ENCODE_DECODE_U32V_BUFFER.p() as *const u8,
            (CHECK_ENCODE_DECODE_U32V_BUFFER.p() as *mut u8).offset(CHECK_ENCODE_DECODE_U32V_SIZE as isize),
            0
        )
    );
    let result = Decoder::read_u32v::<DecoderNoName, NoValidationTag>(
        decoder,
        CHECK_ENCODE_DECODE_U32V_BUFFER.p() as *const u8,
        DecoderNoName::new(c"LEB32".as_ptr()),
    )
    .first;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_u32(
            &raw mut gtest_ar,
            c"val".as_ptr(),
            c"result".as_ptr(),
            &raw const val,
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
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    104,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub static CHECK_ENCODE_DECODE_U32V_BUFFER: rt::Global<[u8; CHECK_ENCODE_DECODE_U32V_SIZE as usize]> =
    rt::Global::zeroed();

pub const CHECK_ENCODE_DECODE_U32V_SIZE: i32 = 16;

pub unsafe fn check_encode_decode_i64v(val: isize) {
    let mut ptr = CHECK_ENCODE_DECODE_I64V_BUFFER.p() as *mut u8;
    LEBHelper::write_i64v(&raw mut ptr, val);
    rt::object!(
        decoder = Decoder::construct_with_start(
            CHECK_ENCODE_DECODE_I64V_BUFFER.p() as *const u8,
            (CHECK_ENCODE_DECODE_I64V_BUFFER.p() as *mut u8).offset(CHECK_ENCODE_DECODE_I64V_SIZE as isize),
            0
        )
    );
    let result = Decoder::read_i64v::<DecoderNoName, NoValidationTag>(
        decoder,
        CHECK_ENCODE_DECODE_I64V_BUFFER.p() as *const u8,
        DecoderNoName::new(c"signed LEB64".as_ptr()),
    )
    .first;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_isize(&raw mut gtest_ar, c"val".as_ptr(), c"result".as_ptr(), val, result);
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
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    105,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub static CHECK_ENCODE_DECODE_I64V_BUFFER: rt::Global<[u8; CHECK_ENCODE_DECODE_I64V_SIZE as usize]> =
    rt::Global::zeroed();

pub const CHECK_ENCODE_DECODE_I64V_SIZE: i32 = 16;

pub unsafe fn check_encode_decode_u64v(val: usize) {
    let mut ptr = CHECK_ENCODE_DECODE_U64V_BUFFER.p() as *mut u8;
    LEBHelper::write_u64v(&raw mut ptr, val);
    rt::object!(
        decoder = Decoder::construct_with_start(
            CHECK_ENCODE_DECODE_U64V_BUFFER.p() as *const u8,
            (CHECK_ENCODE_DECODE_U64V_BUFFER.p() as *mut u8).offset(CHECK_ENCODE_DECODE_U64V_SIZE as isize),
            0
        )
    );
    let result = Decoder::read_u64v::<DecoderNoName, NoValidationTag>(
        decoder,
        CHECK_ENCODE_DECODE_U64V_BUFFER.p() as *const u8,
        DecoderNoName::new(c"LEB64".as_ptr()),
    )
    .first;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"val".as_ptr(),
            c"result".as_ptr(),
            &raw const val,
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
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    106,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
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

impl LEBHelperTestWriteAndDecodeU32vTest {
    pub unsafe fn test_body(this: *mut Self) {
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

pub static LEB_HELPER_TEST_WRITE_AND_DECODE_U32V_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_leb_helper_test_write_and_decode_u32v_test_test_info() {
    *LEB_HELPER_TEST_WRITE_AND_DECODE_U32V_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLEBHelperTestWriteAndDecodeU32vTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LEBHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WriteAndDecode_u32v".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    110,
                );
                t_2.live()
            },
            get_type_id_leb_helper_test(),
            SuiteApiResolver::<LEBHelperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<LEBHelperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                110,
            ),
            UniquePtrLEBHelperTestWriteAndDecodeU32vTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LEBHelperTestWriteAndDecodeU32vTest>>(TestFactoryImplVtable::<LEBHelperTestWriteAndDecodeU32vTest>::new_leb_helper_test_write_and_decode_u32v_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LEBHelperTestWriteAndDecodeU32vTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LEBHelperTest::construct(this as *mut LEBHelperTest);
        *(this as *mut *const rt::Table) =
            &raw const LEB_HELPER_TEST_WRITE_AND_DECODE_U32V_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LEBHelperTest::destroy(this as *mut LEBHelperTest); }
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
    type_info: std::ptr::null(),
    slots: LEBHelperTestWriteAndDecodeU32vTestVtable {
        destroy: LEBHelperTestWriteAndDecodeU32vTest::destroy,
        delete: |p0| unsafe {
            LEBHelperTestWriteAndDecodeU32vTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LEBHelperTestWriteAndDecodeU32vTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTestWriteAndDecodeI32vTest {
    pub base: LEBHelperTest,
}

impl LEBHelperTestWriteAndDecodeI32vTest {
    pub unsafe fn test_body(this: *mut Self) {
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
            check_encode_decode_i32v(bit_cast::<u32, i32>(&raw const val));
            val = val << 1;
        }
        let mut val: u32 = 0xFFFFFF3B;
        while val != 0 {
            check_encode_decode_i32v(bit_cast::<u32, i32>(&raw const val));
            val = val << 1;
        }
    }
}

pub static LEB_HELPER_TEST_WRITE_AND_DECODE_I32V_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_leb_helper_test_write_and_decode_i32v_test_test_info() {
    *LEB_HELPER_TEST_WRITE_AND_DECODE_I32V_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLEBHelperTestWriteAndDecodeI32vTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LEBHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WriteAndDecode_i32v".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            get_type_id_leb_helper_test(),
            SuiteApiResolver::<LEBHelperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<LEBHelperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrLEBHelperTestWriteAndDecodeI32vTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LEBHelperTestWriteAndDecodeI32vTest>>(TestFactoryImplVtable::<LEBHelperTestWriteAndDecodeI32vTest>::new_leb_helper_test_write_and_decode_i32v_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LEBHelperTestWriteAndDecodeI32vTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LEBHelperTest::construct(this as *mut LEBHelperTest);
        *(this as *mut *const rt::Table) =
            &raw const LEB_HELPER_TEST_WRITE_AND_DECODE_I32V_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LEBHelperTest::destroy(this as *mut LEBHelperTest); }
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
    type_info: std::ptr::null(),
    slots: LEBHelperTestWriteAndDecodeI32vTestVtable {
        destroy: LEBHelperTestWriteAndDecodeI32vTest::destroy,
        delete: |p0| unsafe {
            LEBHelperTestWriteAndDecodeI32vTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LEBHelperTestWriteAndDecodeI32vTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTestWriteAndDecodeU64vTest {
    pub base: LEBHelperTest,
}

impl LEBHelperTestWriteAndDecodeU64vTest {
    pub unsafe fn test_body(this: *mut Self) {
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

pub static LEB_HELPER_TEST_WRITE_AND_DECODE_U64V_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_leb_helper_test_write_and_decode_u64v_test_test_info() {
    *LEB_HELPER_TEST_WRITE_AND_DECODE_U64V_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLEBHelperTestWriteAndDecodeU64vTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LEBHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WriteAndDecode_u64v".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            get_type_id_leb_helper_test(),
            SuiteApiResolver::<LEBHelperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<LEBHelperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                150,
            ),
            UniquePtrLEBHelperTestWriteAndDecodeU64vTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LEBHelperTestWriteAndDecodeU64vTest>>(TestFactoryImplVtable::<LEBHelperTestWriteAndDecodeU64vTest>::new_leb_helper_test_write_and_decode_u64v_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LEBHelperTestWriteAndDecodeU64vTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LEBHelperTest::construct(this as *mut LEBHelperTest);
        *(this as *mut *const rt::Table) =
            &raw const LEB_HELPER_TEST_WRITE_AND_DECODE_U64V_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LEBHelperTest::destroy(this as *mut LEBHelperTest); }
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
    type_info: std::ptr::null(),
    slots: LEBHelperTestWriteAndDecodeU64vTestVtable {
        destroy: LEBHelperTestWriteAndDecodeU64vTest::destroy,
        delete: |p0| unsafe {
            LEBHelperTestWriteAndDecodeU64vTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LEBHelperTestWriteAndDecodeU64vTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTestWriteAndDecodeI64vTest {
    pub base: LEBHelperTest,
}

impl LEBHelperTestWriteAndDecodeI64vTest {
    pub unsafe fn test_body(this: *mut Self) {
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
            check_encode_decode_i64v(bit_cast::<usize, isize>(&raw const val));
            val = val << 1;
        }
        let mut val: usize = 0xFFFFFFFFFFFFFF3B;
        while val != 0 {
            check_encode_decode_i64v(bit_cast::<usize, isize>(&raw const val));
            val = val << 1;
        }
    }
}

pub static LEB_HELPER_TEST_WRITE_AND_DECODE_I64V_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_leb_helper_test_write_and_decode_i64v_test_test_info() {
    *LEB_HELPER_TEST_WRITE_AND_DECODE_I64V_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLEBHelperTestWriteAndDecodeI64vTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LEBHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WriteAndDecode_i64v".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            get_type_id_leb_helper_test(),
            SuiteApiResolver::<LEBHelperTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<LEBHelperTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                164,
            ),
            UniquePtrLEBHelperTestWriteAndDecodeI64vTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LEBHelperTestWriteAndDecodeI64vTest>>(TestFactoryImplVtable::<LEBHelperTestWriteAndDecodeI64vTest>::new_leb_helper_test_write_and_decode_i64v_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LEBHelperTestWriteAndDecodeI64vTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LEBHelperTest::construct(this as *mut LEBHelperTest);
        *(this as *mut *const rt::Table) =
            &raw const LEB_HELPER_TEST_WRITE_AND_DECODE_I64V_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LEBHelperTest::destroy(this as *mut LEBHelperTest); }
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
    type_info: std::ptr::null(),
    slots: LEBHelperTestWriteAndDecodeI64vTestVtable {
        destroy: LEBHelperTestWriteAndDecodeI64vTest::destroy,
        delete: |p0| unsafe {
            LEBHelperTestWriteAndDecodeI64vTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LEBHelperTestWriteAndDecodeI64vTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
