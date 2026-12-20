// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/division-by-constant-unittest.cc

use crate::lib::memory::{
    UniquePtrDivisionByConstantSigned32Test, UniquePtrDivisionByConstantSigned64Test,
    UniquePtrDivisionByConstantUnsigned32Test, UniquePtrDivisionByConstantUnsigned64Test, allocator, make_unique,
};
use crate::lib::ostream::{Shl, basic_ostream, print_str};
use crate::lib::string::basic_string;
use crate::src::base::division_by_constant::{
    MagicNumbersForDivision, signed_division_by_constant_u32, signed_division_by_constant_usize,
    unsigned_division_by_constant_u32, unsigned_division_by_constant_usize,
};
use crate::src::handles::handles::PrintArrayType;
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

// Check all examples from table 10-1 of "Hacker's Delight".

pub unsafe fn print_u32<T: Copy>(os: *mut basic_ostream, mag: *const MagicNumbersForDivision<T>) -> *mut basic_ostream
where
    basic_ostream: Shl<T>,
{
    print_str(
        basic_ostream::shl_bool(
            print_str(
                basic_ostream::shl_u32(
                    print_str(
                        <basic_ostream as Shl<T>>::shl(print_str(os, c"{ multiplier: ".as_ptr()), (*mag).multiplier),
                        c", shift: ".as_ptr(),
                    ),
                    (*mag).shift,
                ),
                c", add: ".as_ptr(),
            ),
            (*mag).add,
        ),
        c" }".as_ptr(),
    )
}

impl<T: Copy> PrintArrayType<*const MagicNumbersForDivision<T>, T> for *mut basic_ostream
where
    basic_ostream: Shl<T>,
{
    #[inline(always)]
    unsafe fn print_array_type(os: Self, mag: *const MagicNumbersForDivision<T>) -> Self { print_u32::<T>(os, mag) }
}

pub unsafe fn s32(d: i32) -> MagicNumbersForDivision<u32> { signed_division_by_constant_u32(d as u32) }

pub unsafe fn s64(d: isize) -> MagicNumbersForDivision<usize> { signed_division_by_constant_usize(d as usize) }

pub unsafe fn u32_(d: u32) -> MagicNumbersForDivision<u32> { unsigned_division_by_constant_u32(d, 0) }

pub unsafe fn u64_(d: usize) -> MagicNumbersForDivision<usize> { unsigned_division_by_constant_usize(d, 0) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstantSigned32Test {
    pub base: Test,
}

impl DivisionByConstantSigned32Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x99999999U, 1, false)".as_ptr(),
                c"s32(-5)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x99999999, 1, false),
                &s32(-5),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x55555555U, 1, false)".as_ptr(),
                c"s32(-3)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x55555555, 1, false),
                &s32(-3),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut d: i32 = -1;
        let mut k: u32 = 1;
        while k <= (32i32 - 1) as u32 {
            d = d.wrapping_mul(2);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                    &raw mut gtest_ar,
                    c"M32(0x7FFFFFFFU, k - 1, false)".as_ptr(),
                    c"s32(d)".as_ptr(),
                    &MagicNumbersForDivision::<u32>::new(0x7FFFFFFF, k.wrapping_sub(1), false),
                    &s32(d),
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
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            k += 1;
        }
        let mut k: u32 = 1;
        while k <= (32i32 - 2) as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                    &raw mut gtest_ar,
                    c"M32(0x80000001U, k - 1, false)".as_ptr(),
                    c"s32(1 << k)".as_ptr(),
                    &MagicNumbersForDivision::<u32>::new(0x80000001, k.wrapping_sub(1), false),
                    &s32(1 << k),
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
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            54,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            k += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x55555556U, 0, false)".as_ptr(),
                c"s32(3)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x55555556, 0, false),
                &s32(3),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x66666667U, 1, false)".as_ptr(),
                c"s32(5)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x66666667, 1, false),
                &s32(5),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x2AAAAAABU, 0, false)".as_ptr(),
                c"s32(6)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x2AAAAAAB, 0, false),
                &s32(6),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x92492493U, 2, false)".as_ptr(),
                c"s32(7)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x92492493, 2, false),
                &s32(7),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x38E38E39U, 1, false)".as_ptr(),
                c"s32(9)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x38E38E39, 1, false),
                &s32(9),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x66666667U, 2, false)".as_ptr(),
                c"s32(10)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x66666667, 2, false),
                &s32(10),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x2E8BA2E9U, 1, false)".as_ptr(),
                c"s32(11)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x2E8BA2E9, 1, false),
                &s32(11),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x2AAAAAABU, 1, false)".as_ptr(),
                c"s32(12)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x2AAAAAAB, 1, false),
                &s32(12),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x51EB851FU, 3, false)".as_ptr(),
                c"s32(25)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x51EB851F, 3, false),
                &s32(25),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x10624DD3U, 3, false)".as_ptr(),
                c"s32(125)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x10624DD3, 3, false),
                &s32(125),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x68DB8BADU, 8, false)".as_ptr(),
                c"s32(625)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x68DB8BAD, 8, false),
                &s32(625),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        66,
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
        rt::temp!(t_4, UniquePtrDivisionByConstantSigned32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"DivisionByConstant".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Signed32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                45,
            ),
            UniquePtrDivisionByConstantSigned32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DivisionByConstantSigned32Test>>(
                    TestFactoryImplVtable::<DivisionByConstantSigned32Test>::new_division_by_constant_signed32_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DivisionByConstantSigned32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DIVISION_BY_CONSTANT_SIGNED32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstantSigned32TestVtable {
    pub destroy: unsafe fn(*mut DivisionByConstantSigned32Test),
    pub delete: unsafe fn(*mut DivisionByConstantSigned32Test),
    pub set_up: unsafe fn(*mut DivisionByConstantSigned32Test),
    pub tear_down: unsafe fn(*mut DivisionByConstantSigned32Test),
    pub test_body: unsafe fn(*mut DivisionByConstantSigned32Test),
    pub setup: unsafe fn(*mut DivisionByConstantSigned32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIVISION_BY_CONSTANT_SIGNED32_TEST_VTABLE: rt::Const<(rt::VTable<DivisionByConstantSigned32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DivisionByConstantSigned32TestVtable {
            destroy: DivisionByConstantSigned32Test::destroy,
            delete: |p0| unsafe {
                DivisionByConstantSigned32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DivisionByConstantSigned32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstantUnsigned32Test {
    pub base: Test,
}

impl DivisionByConstantUnsigned32Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x00000000U, 0, true)".as_ptr(),
                c"u32(1)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0, 0, true),
                &u32_(1),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut k: u32 = 1;
        while k <= 30 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                    &raw mut gtest_ar,
                    c"M32(1U << (32 - k), 0, false)".as_ptr(),
                    c"u32(1U << k)".as_ptr(),
                    &MagicNumbersForDivision::<u32>::new(1u32.wrapping_shl(32 - k), 0, false),
                    &u32_(1 << k),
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
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            73,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            k += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0xAAAAAAABU, 1, false)".as_ptr(),
                c"u32(3)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xAAAAAAAB, 1, false),
                &u32_(3),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0xCCCCCCCDU, 2, false)".as_ptr(),
                c"u32(5)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xCCCCCCCD, 2, false),
                &u32_(5),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0xAAAAAAABU, 2, false)".as_ptr(),
                c"u32(6)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xAAAAAAAB, 2, false),
                &u32_(6),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x24924925U, 3, true)".as_ptr(),
                c"u32(7)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x24924925, 3, true),
                &u32_(7),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x38E38E39U, 1, false)".as_ptr(),
                c"u32(9)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x38E38E39, 1, false),
                &u32_(9),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0xCCCCCCCDU, 3, false)".as_ptr(),
                c"u32(10)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xCCCCCCCD, 3, false),
                &u32_(10),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0xBA2E8BA3U, 3, false)".as_ptr(),
                c"u32(11)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xBA2E8BA3, 3, false),
                &u32_(11),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0xAAAAAAABU, 3, false)".as_ptr(),
                c"u32(12)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xAAAAAAAB, 3, false),
                &u32_(12),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x51EB851FU, 3, false)".as_ptr(),
                c"u32(25)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x51EB851F, 3, false),
                &u32_(25),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0x10624DD3U, 3, false)".as_ptr(),
                c"u32(125)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x10624DD3, 3, false),
                &u32_(125),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<u32>, MagicNumbersForDivision<u32>>(
                &raw mut gtest_ar,
                c"M32(0xD1B71759U, 9, false)".as_ptr(),
                c"u32(625)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xD1B71759, 9, false),
                &u32_(625),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DIVISION_BY_CONSTANT_UNSIGNED32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_division_by_constant_unsigned32_test_test_info() {
    *DIVISION_BY_CONSTANT_UNSIGNED32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDivisionByConstantUnsigned32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"DivisionByConstant".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unsigned32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                70,
            ),
            UniquePtrDivisionByConstantUnsigned32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DivisionByConstantUnsigned32Test>>(
                    TestFactoryImplVtable::<DivisionByConstantUnsigned32Test>::new_division_by_constant_unsigned32_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DivisionByConstantUnsigned32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DIVISION_BY_CONSTANT_UNSIGNED32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstantUnsigned32TestVtable {
    pub destroy: unsafe fn(*mut DivisionByConstantUnsigned32Test),
    pub delete: unsafe fn(*mut DivisionByConstantUnsigned32Test),
    pub set_up: unsafe fn(*mut DivisionByConstantUnsigned32Test),
    pub tear_down: unsafe fn(*mut DivisionByConstantUnsigned32Test),
    pub test_body: unsafe fn(*mut DivisionByConstantUnsigned32Test),
    pub setup: unsafe fn(*mut DivisionByConstantUnsigned32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIVISION_BY_CONSTANT_UNSIGNED32_TEST_VTABLE: rt::Const<(
    rt::VTable<DivisionByConstantUnsigned32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DivisionByConstantUnsigned32TestVtable {
        destroy: DivisionByConstantUnsigned32Test::destroy,
        delete: |p0| unsafe {
            DivisionByConstantUnsigned32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DivisionByConstantUnsigned32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstantSigned64Test {
    pub base: Test,
}

impl DivisionByConstantSigned64Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x9999999999999999ULL, 1, false)".as_ptr(),
                c"s64(-5)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x9999999999999999, 1, false),
                &s64(-5),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x5555555555555555ULL, 1, false)".as_ptr(),
                c"s64(-3)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x5555555555555555, 1, false),
                &s64(-3),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut d: isize = -1;
        let mut k: u32 = 1;
        while k <= (64i32 - 1) as u32 {
            d = d.wrapping_mul(2);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                    &raw mut gtest_ar,
                    c"M64(0x7FFFFFFFFFFFFFFFULL, k - 1, false)".as_ptr(),
                    c"s64(d)".as_ptr(),
                    &MagicNumbersForDivision::<usize>::new(0x7FFFFFFFFFFFFFFF, k.wrapping_sub(1), false),
                    &s64(d),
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
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            95,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            k += 1;
        }
        let mut k: u32 = 1;
        while k <= (64i32 - 2) as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                    &raw mut gtest_ar,
                    c"M64(0x8000000000000001ULL, k - 1, false)".as_ptr(),
                    c"s64(1LL << k)".as_ptr(),
                    &MagicNumbersForDivision::<usize>::new(0x8000000000000001, k.wrapping_sub(1), false),
                    &s64((1i64 << k) as isize),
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
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            98,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            k += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x5555555555555556ULL, 0, false)".as_ptr(),
                c"s64(3)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x5555555555555556, 0, false),
                &s64(3),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x6666666666666667ULL, 1, false)".as_ptr(),
                c"s64(5)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x6666666666666667, 1, false),
                &s64(5),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x2AAAAAAAAAAAAAABULL, 0, false)".as_ptr(),
                c"s64(6)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x2AAAAAAAAAAAAAAB, 0, false),
                &s64(6),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x4924924924924925ULL, 1, false)".as_ptr(),
                c"s64(7)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x4924924924924925, 1, false),
                &s64(7),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x1C71C71C71C71C72ULL, 0, false)".as_ptr(),
                c"s64(9)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x1C71C71C71C71C72, 0, false),
                &s64(9),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x6666666666666667ULL, 2, false)".as_ptr(),
                c"s64(10)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x6666666666666667, 2, false),
                &s64(10),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x2E8BA2E8BA2E8BA3ULL, 1, false)".as_ptr(),
                c"s64(11)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x2E8BA2E8BA2E8BA3, 1, false),
                &s64(11),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x2AAAAAAAAAAAAAABULL, 1, false)".as_ptr(),
                c"s64(12)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x2AAAAAAAAAAAAAAB, 1, false),
                &s64(12),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0xA3D70A3D70A3D70BULL, 4, false)".as_ptr(),
                c"s64(25)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xA3D70A3D70A3D70B, 4, false),
                &s64(25),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x20C49BA5E353F7CFULL, 4, false)".as_ptr(),
                c"s64(125)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x20C49BA5E353F7CF, 4, false),
                &s64(125),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x346DC5D63886594BULL, 7, false)".as_ptr(),
                c"s64(625)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x346DC5D63886594B, 7, false),
                &s64(625),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DIVISION_BY_CONSTANT_SIGNED64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_division_by_constant_signed64_test_test_info() {
    *DIVISION_BY_CONSTANT_SIGNED64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDivisionByConstantSigned64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"DivisionByConstant".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Signed64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrDivisionByConstantSigned64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DivisionByConstantSigned64Test>>(
                    TestFactoryImplVtable::<DivisionByConstantSigned64Test>::new_division_by_constant_signed64_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DivisionByConstantSigned64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DIVISION_BY_CONSTANT_SIGNED64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstantSigned64TestVtable {
    pub destroy: unsafe fn(*mut DivisionByConstantSigned64Test),
    pub delete: unsafe fn(*mut DivisionByConstantSigned64Test),
    pub set_up: unsafe fn(*mut DivisionByConstantSigned64Test),
    pub tear_down: unsafe fn(*mut DivisionByConstantSigned64Test),
    pub test_body: unsafe fn(*mut DivisionByConstantSigned64Test),
    pub setup: unsafe fn(*mut DivisionByConstantSigned64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIVISION_BY_CONSTANT_SIGNED64_TEST_VTABLE: rt::Const<(rt::VTable<DivisionByConstantSigned64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DivisionByConstantSigned64TestVtable {
            destroy: DivisionByConstantSigned64Test::destroy,
            delete: |p0| unsafe {
                DivisionByConstantSigned64Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DivisionByConstantSigned64Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstantUnsigned64Test {
    pub base: Test,
}

impl DivisionByConstantUnsigned64Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x0000000000000000ULL, 0, true)".as_ptr(),
                c"u64(1)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0, 0, true),
                &u64_(1),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut k: u32 = 1;
        while k <= (64i32 - 2) as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                    &raw mut gtest_ar,
                    c"M64(1ULL << (64 - k), 0, false)".as_ptr(),
                    c"u64(1ULL << k)".as_ptr(),
                    &MagicNumbersForDivision::<usize>::new(1u64.wrapping_shl(64 - k) as usize, 0, false),
                    &u64_((1u64 << k) as usize),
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
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            117,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            k += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0xAAAAAAAAAAAAAAABULL, 1, false)".as_ptr(),
                c"u64(3)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xAAAAAAAAAAAAAAAB, 1, false),
                &u64_(3),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0xCCCCCCCCCCCCCCCDULL, 2, false)".as_ptr(),
                c"u64(5)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xCCCCCCCCCCCCCCCD, 2, false),
                &u64_(5),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0xAAAAAAAAAAAAAAABULL, 2, false)".as_ptr(),
                c"u64(6)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xAAAAAAAAAAAAAAAB, 2, false),
                &u64_(6),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x2492492492492493ULL, 3, true)".as_ptr(),
                c"u64(7)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x2492492492492493, 3, true),
                &u64_(7),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0xE38E38E38E38E38FULL, 3, false)".as_ptr(),
                c"u64(9)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xE38E38E38E38E38F, 3, false),
                &u64_(9),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0xCCCCCCCCCCCCCCCDULL, 3, false)".as_ptr(),
                c"u64(10)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xCCCCCCCCCCCCCCCD, 3, false),
                &u64_(10),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x2E8BA2E8BA2E8BA3ULL, 1, false)".as_ptr(),
                c"u64(11)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x2E8BA2E8BA2E8BA3, 1, false),
                &u64_(11),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0xAAAAAAAAAAAAAAABULL, 3, false)".as_ptr(),
                c"u64(12)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xAAAAAAAAAAAAAAAB, 3, false),
                &u64_(12),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x47AE147AE147AE15ULL, 5, true)".as_ptr(),
                c"u64(25)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x47AE147AE147AE15, 5, true),
                &u64_(25),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x0624DD2F1A9FBE77ULL, 7, true)".as_ptr(),
                c"u64(125)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x0624DD2F1A9FBE77, 7, true),
                &u64_(125),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MagicNumbersForDivision<usize>, MagicNumbersForDivision<usize>>(
                &raw mut gtest_ar,
                c"M64(0x346DC5D63886594BULL, 7, false)".as_ptr(),
                c"u64(625)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x346DC5D63886594B, 7, false),
                &u64_(625),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DIVISION_BY_CONSTANT_UNSIGNED64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_division_by_constant_unsigned64_test_test_info() {
    *DIVISION_BY_CONSTANT_UNSIGNED64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDivisionByConstantUnsigned64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"DivisionByConstant".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unsigned64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                114,
            ),
            UniquePtrDivisionByConstantUnsigned64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DivisionByConstantUnsigned64Test>>(
                    TestFactoryImplVtable::<DivisionByConstantUnsigned64Test>::new_division_by_constant_unsigned64_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DivisionByConstantUnsigned64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DIVISION_BY_CONSTANT_UNSIGNED64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstantUnsigned64TestVtable {
    pub destroy: unsafe fn(*mut DivisionByConstantUnsigned64Test),
    pub delete: unsafe fn(*mut DivisionByConstantUnsigned64Test),
    pub set_up: unsafe fn(*mut DivisionByConstantUnsigned64Test),
    pub tear_down: unsafe fn(*mut DivisionByConstantUnsigned64Test),
    pub test_body: unsafe fn(*mut DivisionByConstantUnsigned64Test),
    pub setup: unsafe fn(*mut DivisionByConstantUnsigned64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIVISION_BY_CONSTANT_UNSIGNED64_TEST_VTABLE: rt::Const<(
    rt::VTable<DivisionByConstantUnsigned64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DivisionByConstantUnsigned64TestVtable {
        destroy: DivisionByConstantUnsigned64Test::destroy,
        delete: |p0| unsafe {
            DivisionByConstantUnsigned64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DivisionByConstantUnsigned64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
