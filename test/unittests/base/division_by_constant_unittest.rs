// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/division-by-constant-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrDivisionByConstantSigned32Test, UniquePtrDivisionByConstantSigned64Test,
    UniquePtrDivisionByConstantUnsigned32Test, UniquePtrDivisionByConstantUnsigned64Test, allocator, make_unique,
};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::string;
use crate::src::base::division_by_constant::{
    MagicNumbersForDivision, signed_division_by_constant_u32, signed_division_by_constant_usize,
    unsigned_division_by_constant_u32, unsigned_division_by_constant_usize,
};
use crate::src::base::string_format::OpShl;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

// Check all examples from table 10-1 of "Hacker's Delight".

pub unsafe fn print_u32(os: Ptr<ostream>, mag: Ptr<MagicNumbersForDivision<u32>>) -> Ptr<ostream> {
    print_str(
        print_str(
            print_str(print_str(os, c"{ multiplier: ".p()).shl_u32(mag.multiplier), c", shift: ".p())
                .shl_u32(mag.shift),
            c", add: ".p(),
        )
        .shl_bool(mag.add),
        c" }".p(),
    )
}

pub unsafe fn print_usize(os: Ptr<ostream>, mag: Ptr<MagicNumbersForDivision<usize>>) -> Ptr<ostream> {
    print_str(
        print_str(
            print_str(print_str(os, c"{ multiplier: ".p()).shl_usize(mag.multiplier), c", shift: ".p())
                .shl_u32(mag.shift),
            c", add: ".p(),
        )
        .shl_bool(mag.add),
        c" }".p(),
    )
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<MagicNumbersForDivision<u32>>, u32>: op_shl(os: Self, mag: Ptr<MagicNumbersForDivision<u32>>) -> Self = print_u32);
rt::forward!(Ptr<ostream> as OpShl<Ptr<MagicNumbersForDivision<usize>>, usize>: op_shl(os: Self, mag: Ptr<MagicNumbersForDivision<usize>>) -> Self = print_usize);

pub unsafe fn s32(d: i32) -> MagicNumbersForDivision<u32> { signed_division_by_constant_u32(d as u32) }

pub unsafe fn s64(d: isize) -> MagicNumbersForDivision<usize> { signed_division_by_constant_usize(d as usize) }

pub unsafe fn u32_(d: u32) -> MagicNumbersForDivision<u32> { unsigned_division_by_constant_u32(d, 0) }

pub unsafe fn u64_(d: usize) -> MagicNumbersForDivision<usize> { unsigned_division_by_constant_usize(d, 0) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstantSigned32Test {
    pub base: Test,
}

rt::derives!(DivisionByConstantSigned32Test, base: Test);

impl DivisionByConstantSigned32Test {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x99999999, 1, false)),
            Ptr::to(&mut s32(-5)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x99999999U, 1, false)",
            c"s32(-5)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            46
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x55555555, 1, false)),
            Ptr::to(&mut s32(-3)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x55555555U, 1, false)",
            c"s32(-3)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            47
        );
        let mut d: i32 = -1;
        let mut k: u32 = 1;
        while k <= (32i32 - 1) as u32 {
            {
                d = d.wrapping_mul(2);
                expect_eq_2!(
                    Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x7FFFFFFF, k.wrapping_sub(1), false)),
                    Ptr::to(&mut s32(d)),
                    MagicNumbersForDivision<u32>,
                    MagicNumbersForDivision<u32>,
                    c"M32(0x7FFFFFFFU, k - 1, false)",
                    c"s32(d)",
                    c"../../test/unittests/base/division-by-constant-unittest.cc",
                    51
                );
            }
            k += 1;
        }
        let mut k: u32 = 1;
        while k <= (32i32 - 2) as u32 {
            {
                expect_eq_2!(
                    Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x80000001, k.wrapping_sub(1), false)),
                    Ptr::to(&mut s32(1 << k)),
                    MagicNumbersForDivision<u32>,
                    MagicNumbersForDivision<u32>,
                    c"M32(0x80000001U, k - 1, false)",
                    c"s32(1 << k)",
                    c"../../test/unittests/base/division-by-constant-unittest.cc",
                    54
                );
            }
            k += 1;
        }
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x55555556, 0, false)),
            Ptr::to(&mut s32(3)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x55555556U, 0, false)",
            c"s32(3)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            56
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x66666667, 1, false)),
            Ptr::to(&mut s32(5)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x66666667U, 1, false)",
            c"s32(5)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            57
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x2AAAAAAB, 0, false)),
            Ptr::to(&mut s32(6)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x2AAAAAABU, 0, false)",
            c"s32(6)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            58
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x92492493, 2, false)),
            Ptr::to(&mut s32(7)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x92492493U, 2, false)",
            c"s32(7)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            59
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x38E38E39, 1, false)),
            Ptr::to(&mut s32(9)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x38E38E39U, 1, false)",
            c"s32(9)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            60
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x66666667, 2, false)),
            Ptr::to(&mut s32(10)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x66666667U, 2, false)",
            c"s32(10)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            61
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x2E8BA2E9, 1, false)),
            Ptr::to(&mut s32(11)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x2E8BA2E9U, 1, false)",
            c"s32(11)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            62
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x2AAAAAAB, 1, false)),
            Ptr::to(&mut s32(12)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x2AAAAAABU, 1, false)",
            c"s32(12)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            63
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x51EB851F, 3, false)),
            Ptr::to(&mut s32(25)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x51EB851FU, 3, false)",
            c"s32(25)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            64
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x10624DD3, 3, false)),
            Ptr::to(&mut s32(125)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x10624DD3U, 3, false)",
            c"s32(125)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            65
        );
        expect_eq_2!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x68DB8BAD, 8, false)),
            Ptr::to(&mut s32(625)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x68DB8BADU, 8, false)",
            c"s32(625)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            66
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DivisionByConstant".p(), rt::zeroed!(allocator<i8>))).0),
            c"Signed32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/division-by-constant-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    45,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".p(),
                45,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".p(),
                45,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDivisionByConstantSigned32Test>(
                    TestFactoryImpl::<DivisionByConstantSigned32Test>::new_division_by_constant_signed32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DivisionByConstantSigned32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DIVISION_BY_CONSTANT_SIGNED32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: DivisionByConstantSigned32TestVtable {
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
pub struct DivisionByConstantUnsigned32Test {
    pub base: Test,
}

rt::derives!(DivisionByConstantUnsigned32Test, base: Test);

impl DivisionByConstantUnsigned32Test {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0, 0, true)),
            Ptr::to(&mut u32_(1)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x00000000U, 0, true)",
            c"u32(1)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            71
        );
        let mut k: u32 = 1;
        while k <= 30 {
            {
                expect_eq_2!(
                    Ptr::to(&mut MagicNumbersForDivision::<u32>::new(1u32.wrapping_shl(32 - k), 0, false)),
                    Ptr::to(&mut u32_(1 << k)),
                    MagicNumbersForDivision<u32>,
                    MagicNumbersForDivision<u32>,
                    c"M32(1U << (32 - k), 0, false)",
                    c"u32(1U << k)",
                    c"../../test/unittests/base/division-by-constant-unittest.cc",
                    73
                );
            }
            k += 1;
        }
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0xAAAAAAAB, 1, false)),
            Ptr::to(&mut u32_(3)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0xAAAAAAABU, 1, false)",
            c"u32(3)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            75
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0xCCCCCCCD, 2, false)),
            Ptr::to(&mut u32_(5)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0xCCCCCCCDU, 2, false)",
            c"u32(5)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            76
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0xAAAAAAAB, 2, false)),
            Ptr::to(&mut u32_(6)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0xAAAAAAABU, 2, false)",
            c"u32(6)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            77
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x24924925, 3, true)),
            Ptr::to(&mut u32_(7)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x24924925U, 3, true)",
            c"u32(7)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            78
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x38E38E39, 1, false)),
            Ptr::to(&mut u32_(9)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x38E38E39U, 1, false)",
            c"u32(9)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            79
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0xCCCCCCCD, 3, false)),
            Ptr::to(&mut u32_(10)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0xCCCCCCCDU, 3, false)",
            c"u32(10)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            80
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0xBA2E8BA3, 3, false)),
            Ptr::to(&mut u32_(11)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0xBA2E8BA3U, 3, false)",
            c"u32(11)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            81
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0xAAAAAAAB, 3, false)),
            Ptr::to(&mut u32_(12)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0xAAAAAAABU, 3, false)",
            c"u32(12)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            82
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x51EB851F, 3, false)),
            Ptr::to(&mut u32_(25)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x51EB851FU, 3, false)",
            c"u32(25)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            83
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0x10624DD3, 3, false)),
            Ptr::to(&mut u32_(125)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0x10624DD3U, 3, false)",
            c"u32(125)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            84
        );
        expect_eq_2!(
            Ptr::to(&mut MagicNumbersForDivision::<u32>::new(0xD1B71759, 9, false)),
            Ptr::to(&mut u32_(625)),
            MagicNumbersForDivision<u32>,
            MagicNumbersForDivision<u32>,
            c"M32(0xD1B71759U, 9, false)",
            c"u32(625)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            85
        );
    }
}

pub static DIVISION_BY_CONSTANT_UNSIGNED32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_division_by_constant_unsigned32_test_test_info() {
    *DIVISION_BY_CONSTANT_UNSIGNED32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DivisionByConstant".p(), rt::zeroed!(allocator<i8>))).0),
            c"Unsigned32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/division-by-constant-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    70,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".p(),
                70,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".p(),
                70,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDivisionByConstantUnsigned32Test>(
                    TestFactoryImpl::<DivisionByConstantUnsigned32Test>::new_division_by_constant_unsigned32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DivisionByConstantUnsigned32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DIVISION_BY_CONSTANT_UNSIGNED32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: DivisionByConstantUnsigned32TestVtable {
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
pub struct DivisionByConstantSigned64Test {
    pub base: Test,
}

rt::derives!(DivisionByConstantSigned64Test, base: Test);

impl DivisionByConstantSigned64Test {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x9999999999999999, 1, false)),
            Ptr::to(&mut s64(-5)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x9999999999999999ULL, 1, false)",
            c"s64(-5)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            90
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x5555555555555555, 1, false)),
            Ptr::to(&mut s64(-3)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x5555555555555555ULL, 1, false)",
            c"s64(-3)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            91
        );
        let mut d: isize = -1;
        let mut k: u32 = 1;
        while k <= (64i32 - 1) as u32 {
            {
                d = d.wrapping_mul(2);
                expect_eq_2!(
                    Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x7FFFFFFFFFFFFFFF, k.wrapping_sub(1), false)),
                    Ptr::to(&mut s64(d)),
                    MagicNumbersForDivision<usize>,
                    MagicNumbersForDivision<usize>,
                    c"M64(0x7FFFFFFFFFFFFFFFULL, k - 1, false)",
                    c"s64(d)",
                    c"../../test/unittests/base/division-by-constant-unittest.cc",
                    95
                );
            }
            k += 1;
        }
        let mut k: u32 = 1;
        while k <= (64i32 - 2) as u32 {
            {
                expect_eq_2!(
                    Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x8000000000000001, k.wrapping_sub(1), false)),
                    Ptr::to(&mut s64((1i64 << k) as isize)),
                    MagicNumbersForDivision<usize>,
                    MagicNumbersForDivision<usize>,
                    c"M64(0x8000000000000001ULL, k - 1, false)",
                    c"s64(1LL << k)",
                    c"../../test/unittests/base/division-by-constant-unittest.cc",
                    98
                );
            }
            k += 1;
        }
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x5555555555555556, 0, false)),
            Ptr::to(&mut s64(3)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x5555555555555556ULL, 0, false)",
            c"s64(3)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            100
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x6666666666666667, 1, false)),
            Ptr::to(&mut s64(5)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x6666666666666667ULL, 1, false)",
            c"s64(5)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            101
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x2AAAAAAAAAAAAAAB, 0, false)),
            Ptr::to(&mut s64(6)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x2AAAAAAAAAAAAAABULL, 0, false)",
            c"s64(6)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            102
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x4924924924924925, 1, false)),
            Ptr::to(&mut s64(7)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x4924924924924925ULL, 1, false)",
            c"s64(7)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            103
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x1C71C71C71C71C72, 0, false)),
            Ptr::to(&mut s64(9)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x1C71C71C71C71C72ULL, 0, false)",
            c"s64(9)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            104
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x6666666666666667, 2, false)),
            Ptr::to(&mut s64(10)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x6666666666666667ULL, 2, false)",
            c"s64(10)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            105
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x2E8BA2E8BA2E8BA3, 1, false)),
            Ptr::to(&mut s64(11)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x2E8BA2E8BA2E8BA3ULL, 1, false)",
            c"s64(11)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            106
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x2AAAAAAAAAAAAAAB, 1, false)),
            Ptr::to(&mut s64(12)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x2AAAAAAAAAAAAAABULL, 1, false)",
            c"s64(12)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            107
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0xA3D70A3D70A3D70B, 4, false)),
            Ptr::to(&mut s64(25)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0xA3D70A3D70A3D70BULL, 4, false)",
            c"s64(25)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            108
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x20C49BA5E353F7CF, 4, false)),
            Ptr::to(&mut s64(125)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x20C49BA5E353F7CFULL, 4, false)",
            c"s64(125)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            109
        );
        expect_eq_2!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x346DC5D63886594B, 7, false)),
            Ptr::to(&mut s64(625)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x346DC5D63886594BULL, 7, false)",
            c"s64(625)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            110
        );
    }
}

pub static DIVISION_BY_CONSTANT_SIGNED64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_division_by_constant_signed64_test_test_info() {
    *DIVISION_BY_CONSTANT_SIGNED64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DivisionByConstant".p(), rt::zeroed!(allocator<i8>))).0),
            c"Signed64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/division-by-constant-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    89,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".p(),
                89,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".p(),
                89,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDivisionByConstantSigned64Test>(
                    TestFactoryImpl::<DivisionByConstantSigned64Test>::new_division_by_constant_signed64_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DivisionByConstantSigned64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DIVISION_BY_CONSTANT_SIGNED64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: DivisionByConstantSigned64TestVtable {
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
pub struct DivisionByConstantUnsigned64Test {
    pub base: Test,
}

rt::derives!(DivisionByConstantUnsigned64Test, base: Test);

impl DivisionByConstantUnsigned64Test {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0, 0, true)),
            Ptr::to(&mut u64_(1)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x0000000000000000ULL, 0, true)",
            c"u64(1)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            115
        );
        let mut k: u32 = 1;
        while k <= (64i32 - 2) as u32 {
            {
                expect_eq_2!(
                    Ptr::to(&mut MagicNumbersForDivision::new(1u64.wrapping_shl(64 - k) as usize, 0, false)),
                    Ptr::to(&mut u64_((1u64 << k) as usize)),
                    MagicNumbersForDivision<usize>,
                    MagicNumbersForDivision<usize>,
                    c"M64(1ULL << (64 - k), 0, false)",
                    c"u64(1ULL << k)",
                    c"../../test/unittests/base/division-by-constant-unittest.cc",
                    117
                );
            }
            k += 1;
        }
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0xAAAAAAAAAAAAAAAB, 1, false)),
            Ptr::to(&mut u64_(3)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0xAAAAAAAAAAAAAAABULL, 1, false)",
            c"u64(3)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            119
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0xCCCCCCCCCCCCCCCD, 2, false)),
            Ptr::to(&mut u64_(5)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0xCCCCCCCCCCCCCCCDULL, 2, false)",
            c"u64(5)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            120
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0xAAAAAAAAAAAAAAAB, 2, false)),
            Ptr::to(&mut u64_(6)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0xAAAAAAAAAAAAAAABULL, 2, false)",
            c"u64(6)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            121
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x2492492492492493, 3, true)),
            Ptr::to(&mut u64_(7)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x2492492492492493ULL, 3, true)",
            c"u64(7)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            122
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0xE38E38E38E38E38F, 3, false)),
            Ptr::to(&mut u64_(9)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0xE38E38E38E38E38FULL, 3, false)",
            c"u64(9)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            123
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0xCCCCCCCCCCCCCCCD, 3, false)),
            Ptr::to(&mut u64_(10)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0xCCCCCCCCCCCCCCCDULL, 3, false)",
            c"u64(10)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            124
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x2E8BA2E8BA2E8BA3, 1, false)),
            Ptr::to(&mut u64_(11)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x2E8BA2E8BA2E8BA3ULL, 1, false)",
            c"u64(11)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            125
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0xAAAAAAAAAAAAAAAB, 3, false)),
            Ptr::to(&mut u64_(12)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0xAAAAAAAAAAAAAAABULL, 3, false)",
            c"u64(12)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            126
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x47AE147AE147AE15, 5, true)),
            Ptr::to(&mut u64_(25)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x47AE147AE147AE15ULL, 5, true)",
            c"u64(25)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            127
        );
        expect_eq!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x0624DD2F1A9FBE77, 7, true)),
            Ptr::to(&mut u64_(125)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x0624DD2F1A9FBE77ULL, 7, true)",
            c"u64(125)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            128
        );
        expect_eq_2!(
            Ptr::to(&mut MagicNumbersForDivision::<usize>::new(0x346DC5D63886594B, 7, false)),
            Ptr::to(&mut u64_(625)),
            MagicNumbersForDivision<usize>,
            MagicNumbersForDivision<usize>,
            c"M64(0x346DC5D63886594BULL, 7, false)",
            c"u64(625)",
            c"../../test/unittests/base/division-by-constant-unittest.cc",
            129
        );
    }
}

pub static DIVISION_BY_CONSTANT_UNSIGNED64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_division_by_constant_unsigned64_test_test_info() {
    *DIVISION_BY_CONSTANT_UNSIGNED64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DivisionByConstant".p(), rt::zeroed!(allocator<i8>))).0),
            c"Unsigned64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/division-by-constant-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    114,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".p(),
                114,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/division-by-constant-unittest.cc".p(),
                114,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDivisionByConstantUnsigned64Test>(
                    TestFactoryImpl::<DivisionByConstantUnsigned64Test>::new_division_by_constant_unsigned64_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DivisionByConstantUnsigned64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DIVISION_BY_CONSTANT_UNSIGNED64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: DivisionByConstantUnsigned64TestVtable {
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
