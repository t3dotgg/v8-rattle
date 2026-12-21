// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/bits-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrBitsCountLeadingZeros16Test, UniquePtrBitsCountLeadingZeros32Test, UniquePtrBitsCountLeadingZeros64Test,
    UniquePtrBitsCountPopulation16Test, UniquePtrBitsCountPopulation32Test, UniquePtrBitsCountPopulation64Test,
    UniquePtrBitsCountPopulation8Test, UniquePtrBitsCountTrailingZeros16Test, UniquePtrBitsCountTrailingZeros64Test,
    UniquePtrBitsCountTrailingZerosi32Test, UniquePtrBitsCountTrailingZerosu32Test, UniquePtrBitsIsPowerOfTwo32Test,
    UniquePtrBitsIsPowerOfTwo64Test, UniquePtrBitsRotateRight32Test, UniquePtrBitsRotateRight64Test,
    UniquePtrBitsSignedAddOverflow32Test, UniquePtrBitsSignedDiv32Test, UniquePtrBitsSignedMod32Test,
    UniquePtrBitsSignedMulHigh32Test, UniquePtrBitsSignedMulHighAndAdd32Test, UniquePtrBitsSignedSubOverflow32Test,
    UniquePtrBitsUnsignedAddOverflow32Test, UniquePtrBitsUnsignedDiv32Test, UniquePtrBitsUnsignedMod32Test,
    UniquePtrBitsWhichPowerOfTwo32Test, UniquePtrBitsWhichPowerOfTwo64Test, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::bits;
use crate::src::base::bits::{
    is_power_of_two_usize, rotate_right32, rotate_right64, signed_add_overflow32, signed_div32, signed_mod32,
    signed_mul_high32, signed_mul_high_and_add32, signed_sub_overflow32, unsigned_add_overflow32, unsigned_div32,
    unsigned_mod32, which_power_of_two,
};
use crate::src::copies::base::bits::{
    count_leading_zeros_u16, count_leading_zeros_u32, count_leading_zeros_usize, count_population_u16,
    count_population_u32, count_population_u8, count_population_usize, count_trailing_zeros_i32,
    count_trailing_zeros_u32, is_power_of_two_u32, which_power_of_two_i32, which_power_of_two_isize,
    which_power_of_two_u32,
};
use crate::test_::unittests::copies::src::base::bits::count_trailing_zeros;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
    expect_eq_3, expect_false, expect_false_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountPopulation8Test {
    pub base: Test,
}

rt::derives!(BitsCountPopulation8Test, base: Test);

impl BitsCountPopulation8Test {
    pub unsafe fn test_body(&self) {
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut count_population_u8(0)),
            c"0u",
            c"CountPopulation(uint8_t{0})",
            c"../../test/unittests/base/bits-unittest.cc",
            22
        );
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count_population_u8(1)),
            c"1u",
            c"CountPopulation(uint8_t{1})",
            c"../../test/unittests/base/bits-unittest.cc",
            23
        );
        expect_eq_3!(
            Ptr::to(&mut 2),
            Ptr::to(&mut count_population_u8(0x11)),
            c"2u",
            c"CountPopulation(uint8_t{0x11})",
            c"../../test/unittests/base/bits-unittest.cc",
            24
        );
        expect_eq_3!(
            Ptr::to(&mut 4),
            Ptr::to(&mut count_population_u8(0x0F)),
            c"4u",
            c"CountPopulation(uint8_t{0x0F})",
            c"../../test/unittests/base/bits-unittest.cc",
            25
        );
        expect_eq_3!(
            Ptr::to(&mut 6),
            Ptr::to(&mut count_population_u8(0x3F)),
            c"6u",
            c"CountPopulation(uint8_t{0x3F})",
            c"../../test/unittests/base/bits-unittest.cc",
            26
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"8u".p(), c"CountPopulation(uint8_t{0xFF})".p(), Ptr::to(&mut 8), Ptr::to(&mut count_population_u8(0xFF))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/bits-unittest.cc".p(),
                    27,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"CountPopulation8".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    21,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 21),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                21,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsCountPopulation8Test>(TestFactoryImpl::<
                    BitsCountPopulation8Test,
                >::new_bits_count_population8_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsCountPopulation8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_COUNT_POPULATION8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountPopulation8TestVtable {
    pub destroy: unsafe fn(*mut BitsCountPopulation8Test),
    pub delete: unsafe fn(*mut BitsCountPopulation8Test),
    pub set_up: unsafe fn(*mut BitsCountPopulation8Test),
    pub tear_down: unsafe fn(*mut BitsCountPopulation8Test),
    pub test_body: unsafe fn(*mut BitsCountPopulation8Test),
    pub setup: unsafe fn(*mut BitsCountPopulation8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_COUNT_POPULATION8_TEST_VTABLE: rt::Const<(rt::VTable<BitsCountPopulation8TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsCountPopulation8TestVtable {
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
pub struct BitsCountPopulation16Test {
    pub base: Test,
}

rt::derives!(BitsCountPopulation16Test, base: Test);

impl BitsCountPopulation16Test {
    pub unsafe fn test_body(&self) {
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut count_population_u16(0)),
            c"0u",
            c"CountPopulation(uint16_t{0})",
            c"../../test/unittests/base/bits-unittest.cc",
            31
        );
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count_population_u16(1)),
            c"1u",
            c"CountPopulation(uint16_t{1})",
            c"../../test/unittests/base/bits-unittest.cc",
            32
        );
        expect_eq_3!(
            Ptr::to(&mut 4),
            Ptr::to(&mut count_population_u16(0x1111)),
            c"4u",
            c"CountPopulation(uint16_t{0x1111})",
            c"../../test/unittests/base/bits-unittest.cc",
            33
        );
        expect_eq_3!(
            Ptr::to(&mut 8),
            Ptr::to(&mut count_population_u16(0xF0F0)),
            c"8u",
            c"CountPopulation(uint16_t{0xF0F0})",
            c"../../test/unittests/base/bits-unittest.cc",
            34
        );
        expect_eq_3!(
            Ptr::to(&mut 12),
            Ptr::to(&mut count_population_u16(0xF0FF)),
            c"12u",
            c"CountPopulation(uint16_t{0xF0FF})",
            c"../../test/unittests/base/bits-unittest.cc",
            35
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"16u".p(), c"CountPopulation(uint16_t{0xFFFF})".p(), Ptr::to(&mut 16), Ptr::to(&mut count_population_u16(0xFFFF))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/bits-unittest.cc".p(),
                    36,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BITS_COUNT_POPULATION16_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_count_population16_test_test_info() {
    *BITS_COUNT_POPULATION16_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"CountPopulation16".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    30,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 30),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                30,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsCountPopulation16Test>(TestFactoryImpl::<
                    BitsCountPopulation16Test,
                >::new_bits_count_population16_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsCountPopulation16Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_COUNT_POPULATION16_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountPopulation16TestVtable {
    pub destroy: unsafe fn(*mut BitsCountPopulation16Test),
    pub delete: unsafe fn(*mut BitsCountPopulation16Test),
    pub set_up: unsafe fn(*mut BitsCountPopulation16Test),
    pub tear_down: unsafe fn(*mut BitsCountPopulation16Test),
    pub test_body: unsafe fn(*mut BitsCountPopulation16Test),
    pub setup: unsafe fn(*mut BitsCountPopulation16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_COUNT_POPULATION16_TEST_VTABLE: rt::Const<(rt::VTable<BitsCountPopulation16TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsCountPopulation16TestVtable {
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
pub struct BitsCountPopulation32Test {
    pub base: Test,
}

rt::derives!(BitsCountPopulation32Test, base: Test);

impl BitsCountPopulation32Test {
    pub unsafe fn test_body(&self) {
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut count_population_u32(0)),
            c"0u",
            c"CountPopulation(uint32_t{0})",
            c"../../test/unittests/base/bits-unittest.cc",
            40
        );
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count_population_u32(1)),
            c"1u",
            c"CountPopulation(uint32_t{1})",
            c"../../test/unittests/base/bits-unittest.cc",
            41
        );
        expect_eq_3!(
            Ptr::to(&mut 8),
            Ptr::to(&mut count_population_u32(0x11111111)),
            c"8u",
            c"CountPopulation(uint32_t{0x11111111})",
            c"../../test/unittests/base/bits-unittest.cc",
            42
        );
        expect_eq_3!(
            Ptr::to(&mut 16),
            Ptr::to(&mut count_population_u32(0xF0F0F0F0)),
            c"16u",
            c"CountPopulation(uint32_t{0xF0F0F0F0})",
            c"../../test/unittests/base/bits-unittest.cc",
            43
        );
        expect_eq_3!(
            Ptr::to(&mut 24),
            Ptr::to(&mut count_population_u32(0xFFF0F0FF)),
            c"24u",
            c"CountPopulation(uint32_t{0xFFF0F0FF})",
            c"../../test/unittests/base/bits-unittest.cc",
            44
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"32u".p(), c"CountPopulation(uint32_t{0xFFFFFFFF})".p(), Ptr::to(&mut 32), Ptr::to(&mut count_population_u32(0xFFFFFFFF))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/bits-unittest.cc".p(),
                    45,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BITS_COUNT_POPULATION32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_count_population32_test_test_info() {
    *BITS_COUNT_POPULATION32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"CountPopulation32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    39,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 39),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                39,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsCountPopulation32Test>(TestFactoryImpl::<
                    BitsCountPopulation32Test,
                >::new_bits_count_population32_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsCountPopulation32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_COUNT_POPULATION32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountPopulation32TestVtable {
    pub destroy: unsafe fn(*mut BitsCountPopulation32Test),
    pub delete: unsafe fn(*mut BitsCountPopulation32Test),
    pub set_up: unsafe fn(*mut BitsCountPopulation32Test),
    pub tear_down: unsafe fn(*mut BitsCountPopulation32Test),
    pub test_body: unsafe fn(*mut BitsCountPopulation32Test),
    pub setup: unsafe fn(*mut BitsCountPopulation32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_COUNT_POPULATION32_TEST_VTABLE: rt::Const<(rt::VTable<BitsCountPopulation32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsCountPopulation32TestVtable {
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
pub struct BitsCountPopulation64Test {
    pub base: Test,
}

rt::derives!(BitsCountPopulation64Test, base: Test);

impl BitsCountPopulation64Test {
    pub unsafe fn test_body(&self) {
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut count_population_usize(0)),
            c"0u",
            c"CountPopulation(uint64_t{0})",
            c"../../test/unittests/base/bits-unittest.cc",
            49
        );
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count_population_usize(1)),
            c"1u",
            c"CountPopulation(uint64_t{1})",
            c"../../test/unittests/base/bits-unittest.cc",
            50
        );
        expect_eq_3!(
            Ptr::to(&mut 2),
            Ptr::to(&mut count_population_usize(0x8000000000000001)),
            c"2u",
            c"CountPopulation(uint64_t{0x8000000000000001})",
            c"../../test/unittests/base/bits-unittest.cc",
            51
        );
        expect_eq_3!(
            Ptr::to(&mut 8),
            Ptr::to(&mut count_population_usize(0x11111111)),
            c"8u",
            c"CountPopulation(uint64_t{0x11111111})",
            c"../../test/unittests/base/bits-unittest.cc",
            52
        );
        expect_eq_3!(
            Ptr::to(&mut 16),
            Ptr::to(&mut count_population_usize(0xF0F0F0F0)),
            c"16u",
            c"CountPopulation(uint64_t{0xF0F0F0F0})",
            c"../../test/unittests/base/bits-unittest.cc",
            53
        );
        expect_eq_3!(
            Ptr::to(&mut 24),
            Ptr::to(&mut count_population_usize(0xFFF0F0FF)),
            c"24u",
            c"CountPopulation(uint64_t{0xFFF0F0FF})",
            c"../../test/unittests/base/bits-unittest.cc",
            54
        );
        expect_eq_3!(
            Ptr::to(&mut 32),
            Ptr::to(&mut count_population_usize(0xFFFFFFFF)),
            c"32u",
            c"CountPopulation(uint64_t{0xFFFFFFFF})",
            c"../../test/unittests/base/bits-unittest.cc",
            55
        );
        expect_eq_3!(
            Ptr::to(&mut 16),
            Ptr::to(&mut count_population_usize(0x1111111111111111)),
            c"16u",
            c"CountPopulation(uint64_t{0x1111111111111111})",
            c"../../test/unittests/base/bits-unittest.cc",
            56
        );
        expect_eq_3!(
            Ptr::to(&mut 32),
            Ptr::to(&mut count_population_usize(0xF0F0F0F0F0F0F0F0)),
            c"32u",
            c"CountPopulation(uint64_t{0xF0F0F0F0F0F0F0F0})",
            c"../../test/unittests/base/bits-unittest.cc",
            57
        );
        expect_eq_3!(
            Ptr::to(&mut 48),
            Ptr::to(&mut count_population_usize(0xFFF0F0FFFFF0F0FF)),
            c"48u",
            c"CountPopulation(uint64_t{0xFFF0F0FFFFF0F0FF})",
            c"../../test/unittests/base/bits-unittest.cc",
            58
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"64u".p(), c"CountPopulation(uint64_t{0xFFFFFFFFFFFFFFFF})".p(), Ptr::to(&mut 64), Ptr::to(&mut count_population_usize(0xFFFFFFFFFFFFFFFF))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/bits-unittest.cc".p(),
                    59,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BITS_COUNT_POPULATION64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_count_population64_test_test_info() {
    *BITS_COUNT_POPULATION64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"CountPopulation64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    48,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 48),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                48,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsCountPopulation64Test>(TestFactoryImpl::<
                    BitsCountPopulation64Test,
                >::new_bits_count_population64_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsCountPopulation64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_COUNT_POPULATION64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountPopulation64TestVtable {
    pub destroy: unsafe fn(*mut BitsCountPopulation64Test),
    pub delete: unsafe fn(*mut BitsCountPopulation64Test),
    pub set_up: unsafe fn(*mut BitsCountPopulation64Test),
    pub tear_down: unsafe fn(*mut BitsCountPopulation64Test),
    pub test_body: unsafe fn(*mut BitsCountPopulation64Test),
    pub setup: unsafe fn(*mut BitsCountPopulation64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_COUNT_POPULATION64_TEST_VTABLE: rt::Const<(rt::VTable<BitsCountPopulation64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsCountPopulation64TestVtable {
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
pub struct BitsCountLeadingZeros16Test {
    pub base: Test,
}

rt::derives!(BitsCountLeadingZeros16Test, base: Test);

impl BitsCountLeadingZeros16Test {
    pub unsafe fn test_body(&self) {
        expect_eq_3!(
            Ptr::to(&mut 16),
            Ptr::to(&mut count_leading_zeros_u16(0)),
            c"16u",
            c"CountLeadingZeros(uint16_t{0})",
            c"../../test/unittests/base/bits-unittest.cc",
            63
        );
        expect_eq_3!(
            Ptr::to(&mut 15),
            Ptr::to(&mut count_leading_zeros_u16(1)),
            c"15u",
            c"CountLeadingZeros(uint16_t{1})",
            c"../../test/unittests/base/bits-unittest.cc",
            64
        );
        let mut shift_i: u16 = 0;
        while shift_i <= 15 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            65,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"15u - shift".p(), c"CountLeadingZeros(static_cast<uint16_t>(1 << shift))".p(), Ptr::to(&mut 15u32.wrapping_sub(shift as u32)), Ptr::to(&mut count_leading_zeros_u16(1i32.wrapping_shl(shift as u32) as u16))));
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/bits-unittest.cc".p(),
                                        67,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"4u".p(), c"CountLeadingZeros(uint16_t{0x0F0F})".p(), Ptr::to(&mut 4), Ptr::to(&mut count_leading_zeros_u16(0x0F0F))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/bits-unittest.cc".p(),
                    69,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BITS_COUNT_LEADING_ZEROS16_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_count_leading_zeros16_test_test_info() {
    *BITS_COUNT_LEADING_ZEROS16_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"CountLeadingZeros16".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    62,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 62),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                62,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsCountLeadingZeros16Test>(
                    TestFactoryImpl::<BitsCountLeadingZeros16Test>::new_bits_count_leading_zeros16_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsCountLeadingZeros16Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_COUNT_LEADING_ZEROS16_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountLeadingZeros16TestVtable {
    pub destroy: unsafe fn(*mut BitsCountLeadingZeros16Test),
    pub delete: unsafe fn(*mut BitsCountLeadingZeros16Test),
    pub set_up: unsafe fn(*mut BitsCountLeadingZeros16Test),
    pub tear_down: unsafe fn(*mut BitsCountLeadingZeros16Test),
    pub test_body: unsafe fn(*mut BitsCountLeadingZeros16Test),
    pub setup: unsafe fn(*mut BitsCountLeadingZeros16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_COUNT_LEADING_ZEROS16_TEST_VTABLE: rt::Const<(rt::VTable<BitsCountLeadingZeros16TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsCountLeadingZeros16TestVtable {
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
pub struct BitsCountLeadingZeros32Test {
    pub base: Test,
}

rt::derives!(BitsCountLeadingZeros32Test, base: Test);

impl BitsCountLeadingZeros32Test {
    pub unsafe fn test_body(&self) {
        expect_eq_3!(
            Ptr::to(&mut 32),
            Ptr::to(&mut count_leading_zeros_u32(0)),
            c"32u",
            c"CountLeadingZeros(uint32_t{0})",
            c"../../test/unittests/base/bits-unittest.cc",
            73
        );
        expect_eq_3!(
            Ptr::to(&mut 31),
            Ptr::to(&mut count_leading_zeros_u32(1)),
            c"31u",
            c"CountLeadingZeros(uint32_t{1})",
            c"../../test/unittests/base/bits-unittest.cc",
            74
        );
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            75,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"31u - shift".p(), c"CountLeadingZeros(uint32_t{1} << shift)".p(), Ptr::to(&mut 31u32.wrapping_sub(shift)), Ptr::to(&mut count_leading_zeros_u32(1u32.wrapping_shl(shift)))));
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/bits-unittest.cc".p(),
                                        76,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"4u".p(), c"CountLeadingZeros(uint32_t{0x0F0F0F0F})".p(), Ptr::to(&mut 4), Ptr::to(&mut count_leading_zeros_u32(0x0F0F0F0F))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/bits-unittest.cc".p(),
                    78,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BITS_COUNT_LEADING_ZEROS32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_count_leading_zeros32_test_test_info() {
    *BITS_COUNT_LEADING_ZEROS32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"CountLeadingZeros32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    72,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 72),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                72,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsCountLeadingZeros32Test>(
                    TestFactoryImpl::<BitsCountLeadingZeros32Test>::new_bits_count_leading_zeros32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsCountLeadingZeros32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_COUNT_LEADING_ZEROS32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountLeadingZeros32TestVtable {
    pub destroy: unsafe fn(*mut BitsCountLeadingZeros32Test),
    pub delete: unsafe fn(*mut BitsCountLeadingZeros32Test),
    pub set_up: unsafe fn(*mut BitsCountLeadingZeros32Test),
    pub tear_down: unsafe fn(*mut BitsCountLeadingZeros32Test),
    pub test_body: unsafe fn(*mut BitsCountLeadingZeros32Test),
    pub setup: unsafe fn(*mut BitsCountLeadingZeros32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_COUNT_LEADING_ZEROS32_TEST_VTABLE: rt::Const<(rt::VTable<BitsCountLeadingZeros32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsCountLeadingZeros32TestVtable {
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
pub struct BitsCountLeadingZeros64Test {
    pub base: Test,
}

rt::derives!(BitsCountLeadingZeros64Test, base: Test);

impl BitsCountLeadingZeros64Test {
    pub unsafe fn test_body(&self) {
        expect_eq_3!(
            Ptr::to(&mut 64),
            Ptr::to(&mut count_leading_zeros_usize(0)),
            c"64u",
            c"CountLeadingZeros(uint64_t{0})",
            c"../../test/unittests/base/bits-unittest.cc",
            82
        );
        expect_eq_3!(
            Ptr::to(&mut 63),
            Ptr::to(&mut count_leading_zeros_usize(1)),
            c"63u",
            c"CountLeadingZeros(uint64_t{1})",
            c"../../test/unittests/base/bits-unittest.cc",
            83
        );
        let mut shift_i: u32 = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            84,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"63u - shift".p(), c"CountLeadingZeros(uint64_t{1} << shift)".p(), Ptr::to(&mut 63u32.wrapping_sub(shift)), Ptr::to(&mut count_leading_zeros_usize(1usize.wrapping_shl(shift)))));
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/bits-unittest.cc".p(),
                                        85,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        expect_eq_3!(
            Ptr::to(&mut 36),
            Ptr::to(&mut count_leading_zeros_usize(0x0F0F0F0F)),
            c"36u",
            c"CountLeadingZeros(uint64_t{0x0F0F0F0F})",
            c"../../test/unittests/base/bits-unittest.cc",
            87
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"4u".p(), c"CountLeadingZeros(uint64_t{0x0F0F0F0F00000000})".p(), Ptr::to(&mut 4), Ptr::to(&mut count_leading_zeros_usize(0x0F0F0F0F00000000))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/bits-unittest.cc".p(),
                    88,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BITS_COUNT_LEADING_ZEROS64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_count_leading_zeros64_test_test_info() {
    *BITS_COUNT_LEADING_ZEROS64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"CountLeadingZeros64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    81,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 81),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                81,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsCountLeadingZeros64Test>(
                    TestFactoryImpl::<BitsCountLeadingZeros64Test>::new_bits_count_leading_zeros64_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsCountLeadingZeros64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_COUNT_LEADING_ZEROS64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountLeadingZeros64TestVtable {
    pub destroy: unsafe fn(*mut BitsCountLeadingZeros64Test),
    pub delete: unsafe fn(*mut BitsCountLeadingZeros64Test),
    pub set_up: unsafe fn(*mut BitsCountLeadingZeros64Test),
    pub tear_down: unsafe fn(*mut BitsCountLeadingZeros64Test),
    pub test_body: unsafe fn(*mut BitsCountLeadingZeros64Test),
    pub setup: unsafe fn(*mut BitsCountLeadingZeros64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_COUNT_LEADING_ZEROS64_TEST_VTABLE: rt::Const<(rt::VTable<BitsCountLeadingZeros64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsCountLeadingZeros64TestVtable {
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
pub struct BitsCountTrailingZeros16Test {
    pub base: Test,
}

rt::derives!(BitsCountTrailingZeros16Test, base: Test);

impl BitsCountTrailingZeros16Test {
    pub unsafe fn test_body(&self) {
        expect_eq_3!(
            Ptr::to(&mut 16),
            Ptr::to(&mut count_trailing_zeros(0)),
            c"16u",
            c"CountTrailingZeros(uint16_t{0})",
            c"../../test/unittests/base/bits-unittest.cc",
            92
        );
        expect_eq_3!(
            Ptr::to(&mut 15),
            Ptr::to(&mut count_trailing_zeros(0x8000)),
            c"15u",
            c"CountTrailingZeros(uint16_t{0x8000})",
            c"../../test/unittests/base/bits-unittest.cc",
            93
        );
        let mut shift_i: u16 = 0;
        while shift_i <= 15 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            94,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            expect_eq_2!(
                                shift.p(),
                                Ptr::to(&mut count_trailing_zeros(1i32.wrapping_shl(shift as u32) as u16)),
                                u16,
                                u32,
                                c"shift",
                                c"CountTrailingZeros(static_cast<uint16_t>(1 << shift))",
                                c"../../test/unittests/base/bits-unittest.cc",
                                95
                            );
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"4u".p(), c"CountTrailingZeros(uint16_t{0xF0F0u})".p(), Ptr::to(&mut 4), Ptr::to(&mut count_trailing_zeros(0xF0F0))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/bits-unittest.cc".p(),
                    97,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BITS_COUNT_TRAILING_ZEROS16_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_count_trailing_zeros16_test_test_info() {
    *BITS_COUNT_TRAILING_ZEROS16_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"CountTrailingZeros16".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    91,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 91),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                91,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsCountTrailingZeros16Test>(
                    TestFactoryImpl::<BitsCountTrailingZeros16Test>::new_bits_count_trailing_zeros16_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsCountTrailingZeros16Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_COUNT_TRAILING_ZEROS16_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountTrailingZeros16TestVtable {
    pub destroy: unsafe fn(*mut BitsCountTrailingZeros16Test),
    pub delete: unsafe fn(*mut BitsCountTrailingZeros16Test),
    pub set_up: unsafe fn(*mut BitsCountTrailingZeros16Test),
    pub tear_down: unsafe fn(*mut BitsCountTrailingZeros16Test),
    pub test_body: unsafe fn(*mut BitsCountTrailingZeros16Test),
    pub setup: unsafe fn(*mut BitsCountTrailingZeros16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_COUNT_TRAILING_ZEROS16_TEST_VTABLE: rt::Const<(rt::VTable<BitsCountTrailingZeros16TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsCountTrailingZeros16TestVtable {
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
pub struct BitsCountTrailingZerosu32Test {
    pub base: Test,
}

rt::derives!(BitsCountTrailingZerosu32Test, base: Test);

impl BitsCountTrailingZerosu32Test {
    pub unsafe fn test_body(&self) {
        expect_eq_3!(
            Ptr::to(&mut 32),
            Ptr::to(&mut count_trailing_zeros_u32(0)),
            c"32u",
            c"CountTrailingZeros(uint32_t{0})",
            c"../../test/unittests/base/bits-unittest.cc",
            101
        );
        expect_eq_3!(
            Ptr::to(&mut 31),
            Ptr::to(&mut count_trailing_zeros_u32(0x80000000)),
            c"31u",
            c"CountTrailingZeros(uint32_t{0x80000000})",
            c"../../test/unittests/base/bits-unittest.cc",
            102
        );
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            103,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"shift".p(), c"CountTrailingZeros(uint32_t{1} << shift)".p(), shift.p(), Ptr::to(&mut count_trailing_zeros_u32(1u32.wrapping_shl(shift)))));
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/bits-unittest.cc".p(),
                                        104,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"4u".p(), c"CountTrailingZeros(uint32_t{0xF0F0F0F0u})".p(), Ptr::to(&mut 4), Ptr::to(&mut count_trailing_zeros_u32(0xF0F0F0F0))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/bits-unittest.cc".p(),
                    106,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BITS_COUNT_TRAILING_ZEROSU32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_count_trailing_zerosu32_test_test_info() {
    *BITS_COUNT_TRAILING_ZEROSU32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"CountTrailingZerosu32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    100,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 100),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                100,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsCountTrailingZerosu32Test>(
                    TestFactoryImpl::<BitsCountTrailingZerosu32Test>::new_bits_count_trailing_zerosu32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsCountTrailingZerosu32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_COUNT_TRAILING_ZEROSU32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountTrailingZerosu32TestVtable {
    pub destroy: unsafe fn(*mut BitsCountTrailingZerosu32Test),
    pub delete: unsafe fn(*mut BitsCountTrailingZerosu32Test),
    pub set_up: unsafe fn(*mut BitsCountTrailingZerosu32Test),
    pub tear_down: unsafe fn(*mut BitsCountTrailingZerosu32Test),
    pub test_body: unsafe fn(*mut BitsCountTrailingZerosu32Test),
    pub setup: unsafe fn(*mut BitsCountTrailingZerosu32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_COUNT_TRAILING_ZEROSU32_TEST_VTABLE: rt::Const<(rt::VTable<BitsCountTrailingZerosu32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsCountTrailingZerosu32TestVtable {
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
pub struct BitsCountTrailingZerosi32Test {
    pub base: Test,
}

rt::derives!(BitsCountTrailingZerosi32Test, base: Test);

impl BitsCountTrailingZerosi32Test {
    pub unsafe fn test_body(&self) {
        expect_eq_3!(
            Ptr::to(&mut 32),
            Ptr::to(&mut count_trailing_zeros_i32(0)),
            c"32u",
            c"CountTrailingZeros(int32_t{0})",
            c"../../test/unittests/base/bits-unittest.cc",
            110
        );
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            111,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"shift".p(), c"CountTrailingZeros(int32_t{1} << shift)".p(), shift.p(), Ptr::to(&mut count_trailing_zeros_i32(1i32.wrapping_shl(shift)))));
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/bits-unittest.cc".p(),
                                        112,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        expect_eq_3!(
            Ptr::to(&mut 4),
            Ptr::to(&mut count_trailing_zeros_i32(0x70F0F0F0)),
            c"4u",
            c"CountTrailingZeros(int32_t{0x70F0F0F0u})",
            c"../../test/unittests/base/bits-unittest.cc",
            114
        );
        expect_eq_3!(
            Ptr::to(&mut 2),
            Ptr::to(&mut count_trailing_zeros_i32(-4)),
            c"2u",
            c"CountTrailingZeros(int32_t{-4})",
            c"../../test/unittests/base/bits-unittest.cc",
            115
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"0u".p(), c"CountTrailingZeros(int32_t{-1})".p(), Ptr::to(&mut 0), Ptr::to(&mut count_trailing_zeros_i32(-1))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/bits-unittest.cc".p(),
                    116,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BITS_COUNT_TRAILING_ZEROSI32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_count_trailing_zerosi32_test_test_info() {
    *BITS_COUNT_TRAILING_ZEROSI32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"CountTrailingZerosi32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    109,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 109),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                109,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsCountTrailingZerosi32Test>(
                    TestFactoryImpl::<BitsCountTrailingZerosi32Test>::new_bits_count_trailing_zerosi32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsCountTrailingZerosi32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_COUNT_TRAILING_ZEROSI32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountTrailingZerosi32TestVtable {
    pub destroy: unsafe fn(*mut BitsCountTrailingZerosi32Test),
    pub delete: unsafe fn(*mut BitsCountTrailingZerosi32Test),
    pub set_up: unsafe fn(*mut BitsCountTrailingZerosi32Test),
    pub tear_down: unsafe fn(*mut BitsCountTrailingZerosi32Test),
    pub test_body: unsafe fn(*mut BitsCountTrailingZerosi32Test),
    pub setup: unsafe fn(*mut BitsCountTrailingZerosi32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_COUNT_TRAILING_ZEROSI32_TEST_VTABLE: rt::Const<(rt::VTable<BitsCountTrailingZerosi32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsCountTrailingZerosi32TestVtable {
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
pub struct BitsCountTrailingZeros64Test {
    pub base: Test,
}

rt::derives!(BitsCountTrailingZeros64Test, base: Test);

impl BitsCountTrailingZeros64Test {
    pub unsafe fn test_body(&self) {
        expect_eq_3!(
            Ptr::to(&mut 64),
            Ptr::to(&mut bits::count_trailing_zeros(0)),
            c"64u",
            c"CountTrailingZeros(uint64_t{0})",
            c"../../test/unittests/base/bits-unittest.cc",
            120
        );
        expect_eq_3!(
            Ptr::to(&mut 63),
            Ptr::to(&mut bits::count_trailing_zeros(0x8000000000000000)),
            c"63u",
            c"CountTrailingZeros(uint64_t{0x8000000000000000})",
            c"../../test/unittests/base/bits-unittest.cc",
            121
        );
        let mut shift_i: u32 = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            122,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"shift".p(), c"CountTrailingZeros(uint64_t{1} << shift)".p(), shift.p(), Ptr::to(&mut bits::count_trailing_zeros(1usize.wrapping_shl(shift)))));
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/bits-unittest.cc".p(),
                                        123,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        expect_eq_3!(
            Ptr::to(&mut 4),
            Ptr::to(&mut bits::count_trailing_zeros(0xF0F0F0F0)),
            c"4u",
            c"CountTrailingZeros(uint64_t{0xF0F0F0F0})",
            c"../../test/unittests/base/bits-unittest.cc",
            125
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"36u".p(), c"CountTrailingZeros(uint64_t{0xF0F0F0F000000000})".p(), Ptr::to(&mut 36), Ptr::to(&mut bits::count_trailing_zeros(0xF0F0F0F000000000))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/bits-unittest.cc".p(),
                    126,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BITS_COUNT_TRAILING_ZEROS64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_count_trailing_zeros64_test_test_info() {
    *BITS_COUNT_TRAILING_ZEROS64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"CountTrailingZeros64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    119,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 119),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                119,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsCountTrailingZeros64Test>(
                    TestFactoryImpl::<BitsCountTrailingZeros64Test>::new_bits_count_trailing_zeros64_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsCountTrailingZeros64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_COUNT_TRAILING_ZEROS64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountTrailingZeros64TestVtable {
    pub destroy: unsafe fn(*mut BitsCountTrailingZeros64Test),
    pub delete: unsafe fn(*mut BitsCountTrailingZeros64Test),
    pub set_up: unsafe fn(*mut BitsCountTrailingZeros64Test),
    pub tear_down: unsafe fn(*mut BitsCountTrailingZeros64Test),
    pub test_body: unsafe fn(*mut BitsCountTrailingZeros64Test),
    pub setup: unsafe fn(*mut BitsCountTrailingZeros64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_COUNT_TRAILING_ZEROS64_TEST_VTABLE: rt::Const<(rt::VTable<BitsCountTrailingZeros64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsCountTrailingZeros64TestVtable {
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
pub struct BitsIsPowerOfTwo32Test {
    pub base: Test,
}

rt::derives!(BitsIsPowerOfTwo32Test, base: Test);

impl BitsIsPowerOfTwo32Test {
    pub unsafe fn test_body(&self) {
        expect_false!(is_power_of_two_u32(0), c"../../test/unittests/base/bits-unittest.cc", c"IsPowerOfTwo(0U)", 130);
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            131,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            expect_true!(
                                is_power_of_two_u32(1u32.wrapping_shl(shift)),
                                c"../../test/unittests/base/bits-unittest.cc",
                                c"IsPowerOfTwo(1U << shift)",
                                132
                            );
                            expect_false!(
                                is_power_of_two_u32(1u32.wrapping_shl(shift).wrapping_add(5)),
                                c"../../test/unittests/base/bits-unittest.cc",
                                c"IsPowerOfTwo((1U << shift) + 5U)",
                                133
                            );
                            expect_false_2!(
                                is_power_of_two_u32(!1u32.wrapping_shl(shift)),
                                c"../../test/unittests/base/bits-unittest.cc",
                                c"IsPowerOfTwo(~(1U << shift))",
                                134
                            );
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        let mut shift_i: u32 = 2;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            136,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            expect_false_2!(
                                is_power_of_two_u32(1u32.wrapping_shl(shift).wrapping_sub(1)),
                                c"../../test/unittests/base/bits-unittest.cc",
                                c"IsPowerOfTwo((1U << shift) - 1U)",
                                137
                            );
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        expect_false_2!(
            is_power_of_two_u32(0xFFFFFFFF),
            c"../../test/unittests/base/bits-unittest.cc",
            c"IsPowerOfTwo(0xFFFFFFFF)",
            139
        );
    }
}

pub static BITS_IS_POWER_OF_TWO32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_is_power_of_two32_test_test_info() {
    *BITS_IS_POWER_OF_TWO32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsPowerOfTwo32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    129,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 129),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                129,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsIsPowerOfTwo32Test>(TestFactoryImpl::<
                    BitsIsPowerOfTwo32Test,
                >::new_bits_is_power_of_two32_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsIsPowerOfTwo32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_IS_POWER_OF_TWO32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsIsPowerOfTwo32TestVtable {
    pub destroy: unsafe fn(*mut BitsIsPowerOfTwo32Test),
    pub delete: unsafe fn(*mut BitsIsPowerOfTwo32Test),
    pub set_up: unsafe fn(*mut BitsIsPowerOfTwo32Test),
    pub tear_down: unsafe fn(*mut BitsIsPowerOfTwo32Test),
    pub test_body: unsafe fn(*mut BitsIsPowerOfTwo32Test),
    pub setup: unsafe fn(*mut BitsIsPowerOfTwo32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_IS_POWER_OF_TWO32_TEST_VTABLE: rt::Const<(rt::VTable<BitsIsPowerOfTwo32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsIsPowerOfTwo32TestVtable {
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
pub struct BitsIsPowerOfTwo64Test {
    pub base: Test,
}

rt::derives!(BitsIsPowerOfTwo64Test, base: Test);

impl BitsIsPowerOfTwo64Test {
    pub unsafe fn test_body(&self) {
        expect_false!(
            is_power_of_two_usize(0),
            c"../../test/unittests/base/bits-unittest.cc",
            c"IsPowerOfTwo(uint64_t{0})",
            143
        );
        let mut shift_i: u32 = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            144,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            expect_true!(
                                is_power_of_two_usize(1usize.wrapping_shl(shift)),
                                c"../../test/unittests/base/bits-unittest.cc",
                                c"IsPowerOfTwo(uint64_t{1} << shift)",
                                145
                            );
                            expect_false!(
                                is_power_of_two_usize(1usize.wrapping_shl(shift).wrapping_add(5)),
                                c"../../test/unittests/base/bits-unittest.cc",
                                c"IsPowerOfTwo((uint64_t{1} << shift) + 5U)",
                                146
                            );
                            expect_false_2!(
                                is_power_of_two_usize(!1usize.wrapping_shl(shift)),
                                c"../../test/unittests/base/bits-unittest.cc",
                                c"IsPowerOfTwo(~(uint64_t{1} << shift))",
                                147
                            );
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        let mut shift_i: u32 = 2;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            149,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            expect_false_2!(
                                is_power_of_two_usize(1usize.wrapping_shl(shift).wrapping_sub(1)),
                                c"../../test/unittests/base/bits-unittest.cc",
                                c"IsPowerOfTwo((uint64_t{1} << shift) - 1U)",
                                150
                            );
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        expect_false_2!(
            is_power_of_two_usize(0xFFFFFFFFFFFFFFFF),
            c"../../test/unittests/base/bits-unittest.cc",
            c"IsPowerOfTwo(uint64_t{0xFFFFFFFFFFFFFFFF})",
            152
        );
    }
}

pub static BITS_IS_POWER_OF_TWO64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_is_power_of_two64_test_test_info() {
    *BITS_IS_POWER_OF_TWO64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsPowerOfTwo64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    142,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 142),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                142,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsIsPowerOfTwo64Test>(TestFactoryImpl::<
                    BitsIsPowerOfTwo64Test,
                >::new_bits_is_power_of_two64_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsIsPowerOfTwo64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_IS_POWER_OF_TWO64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsIsPowerOfTwo64TestVtable {
    pub destroy: unsafe fn(*mut BitsIsPowerOfTwo64Test),
    pub delete: unsafe fn(*mut BitsIsPowerOfTwo64Test),
    pub set_up: unsafe fn(*mut BitsIsPowerOfTwo64Test),
    pub tear_down: unsafe fn(*mut BitsIsPowerOfTwo64Test),
    pub test_body: unsafe fn(*mut BitsIsPowerOfTwo64Test),
    pub setup: unsafe fn(*mut BitsIsPowerOfTwo64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_IS_POWER_OF_TWO64_TEST_VTABLE: rt::Const<(rt::VTable<BitsIsPowerOfTwo64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsIsPowerOfTwo64TestVtable {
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
pub struct BitsWhichPowerOfTwo32Test {
    pub base: Test,
}

rt::derives!(BitsWhichPowerOfTwo32Test, base: Test);

impl BitsWhichPowerOfTwo32Test {
    pub unsafe fn test_body(&self) {
        let mut shift_i: i32 = 0;
        while shift_i <= 30 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            156,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            expect_eq_2!(
                                shift.p(),
                                Ptr::to(&mut which_power_of_two_i32(1i32.wrapping_shl(shift as u32))),
                                i32,
                                i32,
                                c"shift",
                                c"WhichPowerOfTwo(int32_t{1} << shift)",
                                c"../../test/unittests/base/bits-unittest.cc",
                                157
                            );
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        let mut shift_i: i32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            159,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            expect_eq_2!(
                                shift.p(),
                                Ptr::to(&mut which_power_of_two_u32(1u32.wrapping_shl(shift as u32))),
                                i32,
                                i32,
                                c"shift",
                                c"WhichPowerOfTwo(uint32_t{1} << shift)",
                                c"../../test/unittests/base/bits-unittest.cc",
                                160
                            );
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
    }
}

pub static BITS_WHICH_POWER_OF_TWO32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_which_power_of_two32_test_test_info() {
    *BITS_WHICH_POWER_OF_TWO32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"WhichPowerOfTwo32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    155,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 155),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                155,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsWhichPowerOfTwo32Test>(
                    TestFactoryImpl::<BitsWhichPowerOfTwo32Test>::new_bits_which_power_of_two32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsWhichPowerOfTwo32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_WHICH_POWER_OF_TWO32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsWhichPowerOfTwo32TestVtable {
    pub destroy: unsafe fn(*mut BitsWhichPowerOfTwo32Test),
    pub delete: unsafe fn(*mut BitsWhichPowerOfTwo32Test),
    pub set_up: unsafe fn(*mut BitsWhichPowerOfTwo32Test),
    pub tear_down: unsafe fn(*mut BitsWhichPowerOfTwo32Test),
    pub test_body: unsafe fn(*mut BitsWhichPowerOfTwo32Test),
    pub setup: unsafe fn(*mut BitsWhichPowerOfTwo32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_WHICH_POWER_OF_TWO32_TEST_VTABLE: rt::Const<(rt::VTable<BitsWhichPowerOfTwo32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsWhichPowerOfTwo32TestVtable {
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
pub struct BitsWhichPowerOfTwo64Test {
    pub base: Test,
}

rt::derives!(BitsWhichPowerOfTwo64Test, base: Test);

impl BitsWhichPowerOfTwo64Test {
    pub unsafe fn test_body(&self) {
        let mut shift_i: i32 = 0;
        while shift_i <= 62 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            165,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            expect_eq_2!(
                                shift.p(),
                                Ptr::to(&mut which_power_of_two_isize(1isize.wrapping_shl(shift as u32))),
                                i32,
                                i32,
                                c"shift",
                                c"WhichPowerOfTwo(int64_t{1} << shift)",
                                c"../../test/unittests/base/bits-unittest.cc",
                                166
                            );
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        let mut shift_i: i32 = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            168,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            expect_eq_2!(
                                shift.p(),
                                Ptr::to(&mut which_power_of_two(1usize.wrapping_shl(shift as u32))),
                                i32,
                                i32,
                                c"shift",
                                c"WhichPowerOfTwo(uint64_t{1} << shift)",
                                c"../../test/unittests/base/bits-unittest.cc",
                                169
                            );
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
    }
}

pub static BITS_WHICH_POWER_OF_TWO64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_which_power_of_two64_test_test_info() {
    *BITS_WHICH_POWER_OF_TWO64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"WhichPowerOfTwo64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    164,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 164),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                164,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsWhichPowerOfTwo64Test>(
                    TestFactoryImpl::<BitsWhichPowerOfTwo64Test>::new_bits_which_power_of_two64_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsWhichPowerOfTwo64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_WHICH_POWER_OF_TWO64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsWhichPowerOfTwo64TestVtable {
    pub destroy: unsafe fn(*mut BitsWhichPowerOfTwo64Test),
    pub delete: unsafe fn(*mut BitsWhichPowerOfTwo64Test),
    pub set_up: unsafe fn(*mut BitsWhichPowerOfTwo64Test),
    pub tear_down: unsafe fn(*mut BitsWhichPowerOfTwo64Test),
    pub test_body: unsafe fn(*mut BitsWhichPowerOfTwo64Test),
    pub setup: unsafe fn(*mut BitsWhichPowerOfTwo64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_WHICH_POWER_OF_TWO64_TEST_VTABLE: rt::Const<(rt::VTable<BitsWhichPowerOfTwo64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsWhichPowerOfTwo64TestVtable {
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
pub struct BitsRotateRight32Test {
    pub base: Test,
}

rt::derives!(BitsRotateRight32Test, base: Test);

impl BitsRotateRight32Test {
    pub unsafe fn test_body(&self) {
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            175,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"0u".p(), c"RotateRight32(0u, shift)".p(), Ptr::to(&mut 0), Ptr::to(&mut rotate_right32(0, shift))));
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/bits-unittest.cc".p(),
                                        176,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut rotate_right32(1, 0)),
            c"1u",
            c"RotateRight32(1, 0)",
            c"../../test/unittests/base/bits-unittest.cc",
            178
        );
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut rotate_right32(2, 1)),
            c"1u",
            c"RotateRight32(2, 1)",
            c"../../test/unittests/base/bits-unittest.cc",
            179
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"0x80000000u".p(), c"RotateRight32(1, 1)".p(), Ptr::to(&mut 0x80000000), Ptr::to(&mut rotate_right32(1, 1))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/bits-unittest.cc".p(),
                    180,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BITS_ROTATE_RIGHT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_rotate_right32_test_test_info() {
    *BITS_ROTATE_RIGHT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"RotateRight32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    174,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 174),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                174,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsRotateRight32Test>(TestFactoryImpl::<
                    BitsRotateRight32Test,
                >::new_bits_rotate_right32_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsRotateRight32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_ROTATE_RIGHT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsRotateRight32TestVtable {
    pub destroy: unsafe fn(*mut BitsRotateRight32Test),
    pub delete: unsafe fn(*mut BitsRotateRight32Test),
    pub set_up: unsafe fn(*mut BitsRotateRight32Test),
    pub tear_down: unsafe fn(*mut BitsRotateRight32Test),
    pub test_body: unsafe fn(*mut BitsRotateRight32Test),
    pub setup: unsafe fn(*mut BitsRotateRight32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_ROTATE_RIGHT32_TEST_VTABLE: rt::Const<(rt::VTable<BitsRotateRight32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsRotateRight32TestVtable {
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
pub struct BitsRotateRight64Test {
    pub base: Test,
}

rt::derives!(BitsRotateRight64Test, base: Test);

impl BitsRotateRight64Test {
    pub unsafe fn test_body(&self) {
        let mut shift_i: usize = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            185,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"shift\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(shift),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !shift_done {
                        {
                            expect_eq_2!(
                                Ptr::to(&mut 0),
                                Ptr::to(&mut rotate_right64(0, shift)),
                                u32,
                                usize,
                                c"0u",
                                c"RotateRight64(0u, shift)",
                                c"../../test/unittests/base/bits-unittest.cc",
                                186
                            );
                        }
                        shift_done = true;
                    }
                }
            }
            shift_i += 1;
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut rotate_right64(1, 0)),
            u32,
            usize,
            c"1u",
            c"RotateRight64(1, 0)",
            c"../../test/unittests/base/bits-unittest.cc",
            188
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut rotate_right64(2, 1)),
            u32,
            usize,
            c"1u",
            c"RotateRight64(2, 1)",
            c"../../test/unittests/base/bits-unittest.cc",
            189
        );
        expect_eq_2!(
            Ptr::to(&mut 0x8000000000000000),
            Ptr::to(&mut rotate_right64(1, 1)),
            usize,
            usize,
            c"uint64_t{0x8000000000000000}",
            c"RotateRight64(1, 1)",
            c"../../test/unittests/base/bits-unittest.cc",
            190
        );
    }
}

pub static BITS_ROTATE_RIGHT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_rotate_right64_test_test_info() {
    *BITS_ROTATE_RIGHT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"RotateRight64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    184,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 184),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                184,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsRotateRight64Test>(TestFactoryImpl::<
                    BitsRotateRight64Test,
                >::new_bits_rotate_right64_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsRotateRight64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_ROTATE_RIGHT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsRotateRight64TestVtable {
    pub destroy: unsafe fn(*mut BitsRotateRight64Test),
    pub delete: unsafe fn(*mut BitsRotateRight64Test),
    pub set_up: unsafe fn(*mut BitsRotateRight64Test),
    pub tear_down: unsafe fn(*mut BitsRotateRight64Test),
    pub test_body: unsafe fn(*mut BitsRotateRight64Test),
    pub setup: unsafe fn(*mut BitsRotateRight64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_ROTATE_RIGHT64_TEST_VTABLE: rt::Const<(rt::VTable<BitsRotateRight64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsRotateRight64TestVtable {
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
pub struct BitsSignedAddOverflow32Test {
    pub base: Test,
}

rt::derives!(BitsSignedAddOverflow32Test, base: Test);

impl BitsSignedAddOverflow32Test {
    pub unsafe fn test_body(&self) {
        let mut val: i32 = 0;
        expect_false!(
            signed_add_overflow32(0, 0, val.p()),
            c"../../test/unittests/base/bits-unittest.cc",
            c"SignedAddOverflow32(0, 0, &val)",
            196
        );
        expect_eq!(
            Ptr::to(&mut 0),
            val.p(),
            i32,
            i32,
            c"0",
            c"val",
            c"../../test/unittests/base/bits-unittest.cc",
            197
        );
        expect_true!(
            signed_add_overflow32(i32::MAX, 1, val.p()),
            c"../../test/unittests/base/bits-unittest.cc",
            c"SignedAddOverflow32(std::numeric_limits<int32_t>::max(), 1, &val)",
            199
        );
        expect_eq!(
            Ptr::to(&mut i32::MIN),
            val.p(),
            i32,
            i32,
            c"std::numeric_limits<int32_t>::min()",
            c"val",
            c"../../test/unittests/base/bits-unittest.cc",
            200
        );
        expect_true!(
            signed_add_overflow32(i32::MIN, -1, val.p()),
            c"../../test/unittests/base/bits-unittest.cc",
            c"SignedAddOverflow32(std::numeric_limits<int32_t>::min(), -1, &val)",
            202
        );
        expect_eq!(
            Ptr::to(&mut i32::MAX),
            val.p(),
            i32,
            i32,
            c"std::numeric_limits<int32_t>::max()",
            c"val",
            c"../../test/unittests/base/bits-unittest.cc",
            203
        );
        expect_true!(
            signed_add_overflow32(i32::MAX, i32::MAX, val.p()),
            c"../../test/unittests/base/bits-unittest.cc",
            c"SignedAddOverflow32(std::numeric_limits<int32_t>::max(), std::numeric_limits<int32_t>::max(), &val)",
            205
        );
        expect_eq!(
            Ptr::to(&mut -2),
            val.p(),
            i32,
            i32,
            c"-2",
            c"val",
            c"../../test/unittests/base/bits-unittest.cc",
            206
        );
        let mut i_i: i32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            207,
                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"i\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(i),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !i_done {
                        let mut j_i: i32 = 1;
                        while j_i <= i {
                            let mut j_done = false;
                            while !j_done {
                                let j = j_i;
                                while !j_done {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::object!(t = Message::construct());
                                        gtest_trace_2.construct_message(
                                            c"../../test/unittests/base/bits-unittest.cc".p(),
                                            208,
                                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"j\0")))
                                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                .shl(j),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !j_done {
                                        {
                                            expect_false!(
                                                signed_add_overflow32(i, j, val.p()),
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                c"SignedAddOverflow32(i, j, &val)",
                                                209
                                            );
                                            expect_eq_2!(
                                                Ptr::to(&mut i.wrapping_add(j)),
                                                val.p(),
                                                i32,
                                                i32,
                                                c"i + j",
                                                c"val",
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                210
                                            );
                                        }
                                        j_done = true;
                                    }
                                }
                            }
                            j_i = j_i.wrapping_add(1);
                        }
                        i_done = true;
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_SIGNED_ADD_OVERFLOW32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_signed_add_overflow32_test_test_info() {
    *BITS_SIGNED_ADD_OVERFLOW32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"SignedAddOverflow32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    194,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 194),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                194,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsSignedAddOverflow32Test>(
                    TestFactoryImpl::<BitsSignedAddOverflow32Test>::new_bits_signed_add_overflow32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsSignedAddOverflow32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_SIGNED_ADD_OVERFLOW32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsSignedAddOverflow32TestVtable {
    pub destroy: unsafe fn(*mut BitsSignedAddOverflow32Test),
    pub delete: unsafe fn(*mut BitsSignedAddOverflow32Test),
    pub set_up: unsafe fn(*mut BitsSignedAddOverflow32Test),
    pub tear_down: unsafe fn(*mut BitsSignedAddOverflow32Test),
    pub test_body: unsafe fn(*mut BitsSignedAddOverflow32Test),
    pub setup: unsafe fn(*mut BitsSignedAddOverflow32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_SIGNED_ADD_OVERFLOW32_TEST_VTABLE: rt::Const<(rt::VTable<BitsSignedAddOverflow32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsSignedAddOverflow32TestVtable {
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
pub struct BitsSignedSubOverflow32Test {
    pub base: Test,
}

rt::derives!(BitsSignedSubOverflow32Test, base: Test);

impl BitsSignedSubOverflow32Test {
    pub unsafe fn test_body(&self) {
        let mut val: i32 = 0;
        expect_false!(
            signed_sub_overflow32(0, 0, val.p()),
            c"../../test/unittests/base/bits-unittest.cc",
            c"SignedSubOverflow32(0, 0, &val)",
            218
        );
        expect_eq!(
            Ptr::to(&mut 0),
            val.p(),
            i32,
            i32,
            c"0",
            c"val",
            c"../../test/unittests/base/bits-unittest.cc",
            219
        );
        expect_true!(
            signed_sub_overflow32(i32::MIN, 1, val.p()),
            c"../../test/unittests/base/bits-unittest.cc",
            c"SignedSubOverflow32(std::numeric_limits<int32_t>::min(), 1, &val)",
            221
        );
        expect_eq!(
            Ptr::to(&mut i32::MAX),
            val.p(),
            i32,
            i32,
            c"std::numeric_limits<int32_t>::max()",
            c"val",
            c"../../test/unittests/base/bits-unittest.cc",
            222
        );
        expect_true!(
            signed_sub_overflow32(i32::MAX, -1, val.p()),
            c"../../test/unittests/base/bits-unittest.cc",
            c"SignedSubOverflow32(std::numeric_limits<int32_t>::max(), -1, &val)",
            224
        );
        expect_eq!(
            Ptr::to(&mut i32::MIN),
            val.p(),
            i32,
            i32,
            c"std::numeric_limits<int32_t>::min()",
            c"val",
            c"../../test/unittests/base/bits-unittest.cc",
            225
        );
        let mut i_i: i32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            226,
                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"i\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(i),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !i_done {
                        let mut j_i: i32 = 1;
                        while j_i <= i {
                            let mut j_done = false;
                            while !j_done {
                                let j = j_i;
                                while !j_done {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::object!(t = Message::construct());
                                        gtest_trace_2.construct_message(
                                            c"../../test/unittests/base/bits-unittest.cc".p(),
                                            227,
                                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"j\0")))
                                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                .shl(j),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !j_done {
                                        {
                                            expect_false!(
                                                signed_sub_overflow32(i, j, val.p()),
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                c"SignedSubOverflow32(i, j, &val)",
                                                228
                                            );
                                            expect_eq_2!(
                                                Ptr::to(&mut i.wrapping_sub(j)),
                                                val.p(),
                                                i32,
                                                i32,
                                                c"i - j",
                                                c"val",
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                229
                                            );
                                        }
                                        j_done = true;
                                    }
                                }
                            }
                            j_i = j_i.wrapping_add(1);
                        }
                        i_done = true;
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_SIGNED_SUB_OVERFLOW32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_signed_sub_overflow32_test_test_info() {
    *BITS_SIGNED_SUB_OVERFLOW32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"SignedSubOverflow32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    216,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 216),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                216,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsSignedSubOverflow32Test>(
                    TestFactoryImpl::<BitsSignedSubOverflow32Test>::new_bits_signed_sub_overflow32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsSignedSubOverflow32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_SIGNED_SUB_OVERFLOW32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsSignedSubOverflow32TestVtable {
    pub destroy: unsafe fn(*mut BitsSignedSubOverflow32Test),
    pub delete: unsafe fn(*mut BitsSignedSubOverflow32Test),
    pub set_up: unsafe fn(*mut BitsSignedSubOverflow32Test),
    pub tear_down: unsafe fn(*mut BitsSignedSubOverflow32Test),
    pub test_body: unsafe fn(*mut BitsSignedSubOverflow32Test),
    pub setup: unsafe fn(*mut BitsSignedSubOverflow32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_SIGNED_SUB_OVERFLOW32_TEST_VTABLE: rt::Const<(rt::VTable<BitsSignedSubOverflow32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsSignedSubOverflow32TestVtable {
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
pub struct BitsSignedMulHigh32Test {
    pub base: Test,
}

rt::derives!(BitsSignedMulHigh32Test, base: Test);

impl BitsSignedMulHigh32Test {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut signed_mul_high32(0, 0)),
            i32,
            i32,
            c"0",
            c"SignedMulHigh32(0, 0)",
            c"../../test/unittests/base/bits-unittest.cc",
            236
        );
        let mut i_i: i32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            237,
                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"i\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(i),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !i_done {
                        let mut j_i: i32 = 1;
                        while j_i <= i {
                            let mut j_done = false;
                            while !j_done {
                                let j = j_i;
                                while !j_done {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::object!(t = Message::construct());
                                        gtest_trace_2.construct_message(
                                            c"../../test/unittests/base/bits-unittest.cc".p(),
                                            238,
                                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"j\0")))
                                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                .shl(j),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !j_done {
                                        {
                                            expect_eq_2!(
                                                Ptr::to(&mut 0),
                                                Ptr::to(&mut signed_mul_high32(i, j)),
                                                i32,
                                                i32,
                                                c"0",
                                                c"SignedMulHigh32(i, j)",
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                238
                                            );
                                        }
                                        j_done = true;
                                    }
                                }
                            }
                            j_i = j_i.wrapping_add(1);
                        }
                        i_done = true;
                    }
                }
            }
            i_i += 1;
        }
        expect_eq!(
            Ptr::to(&mut -1073741824),
            Ptr::to(&mut signed_mul_high32(i32::MAX, i32::MIN)),
            i32,
            i32,
            c"-1073741824",
            c"SignedMulHigh32(std::numeric_limits<int32_t>::max(), std::numeric_limits<int32_t>::min())",
            c"../../test/unittests/base/bits-unittest.cc",
            241
        );
        expect_eq!(
            Ptr::to(&mut -1073741824),
            Ptr::to(&mut signed_mul_high32(i32::MIN, i32::MAX)),
            i32,
            i32,
            c"-1073741824",
            c"SignedMulHigh32(std::numeric_limits<int32_t>::min(), std::numeric_limits<int32_t>::max())",
            c"../../test/unittests/base/bits-unittest.cc",
            243
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut signed_mul_high32(1024 * 1024 * 1024, 4)),
            i32,
            i32,
            c"1",
            c"SignedMulHigh32(1024 * 1024 * 1024, 4)",
            c"../../test/unittests/base/bits-unittest.cc",
            244
        );
        expect_eq_2!(
            Ptr::to(&mut 2),
            Ptr::to(&mut signed_mul_high32(8 * 1024, 1024 * 1024)),
            i32,
            i32,
            c"2",
            c"SignedMulHigh32(8 * 1024, 1024 * 1024)",
            c"../../test/unittests/base/bits-unittest.cc",
            245
        );
    }
}

pub static BITS_SIGNED_MUL_HIGH32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_signed_mul_high32_test_test_info() {
    *BITS_SIGNED_MUL_HIGH32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"SignedMulHigh32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    235,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 235),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                235,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsSignedMulHigh32Test>(TestFactoryImpl::<
                    BitsSignedMulHigh32Test,
                >::new_bits_signed_mul_high32_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsSignedMulHigh32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_SIGNED_MUL_HIGH32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsSignedMulHigh32TestVtable {
    pub destroy: unsafe fn(*mut BitsSignedMulHigh32Test),
    pub delete: unsafe fn(*mut BitsSignedMulHigh32Test),
    pub set_up: unsafe fn(*mut BitsSignedMulHigh32Test),
    pub tear_down: unsafe fn(*mut BitsSignedMulHigh32Test),
    pub test_body: unsafe fn(*mut BitsSignedMulHigh32Test),
    pub setup: unsafe fn(*mut BitsSignedMulHigh32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_SIGNED_MUL_HIGH32_TEST_VTABLE: rt::Const<(rt::VTable<BitsSignedMulHigh32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsSignedMulHigh32TestVtable {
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
pub struct BitsSignedMulHighAndAdd32Test {
    pub base: Test,
}

rt::derives!(BitsSignedMulHighAndAdd32Test, base: Test);

impl BitsSignedMulHighAndAdd32Test {
    pub unsafe fn test_body(&self) {
        let mut i_i: i32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            250,
                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"i\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(i),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !i_done {
                        {
                            expect_eq!(
                                i.p(),
                                Ptr::to(&mut signed_mul_high_and_add32(0, 0, i)),
                                i32,
                                i32,
                                c"i",
                                c"SignedMulHighAndAdd32(0, 0, i)",
                                c"../../test/unittests/base/bits-unittest.cc",
                                251
                            );
                            let mut j_i: i32 = 1;
                            while j_i <= i {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        rt::local!(gtest_trace_2, ScopedTrace);
                                        {
                                            rt::object!(t = Message::construct());
                                            gtest_trace_2.construct_message(
                                                c"../../test/unittests/base/bits-unittest.cc".p(),
                                                252,
                                                t.shl_i8_array::<2>(Ptr::new(rt::literal(b"j\0")))
                                                    .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                    .shl(j),
                                            );
                                        }
                                        let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                        while !j_done {
                                            {
                                                expect_eq_2!(
                                                    i.p(),
                                                    Ptr::to(&mut signed_mul_high_and_add32(j, j, i)),
                                                    i32,
                                                    i32,
                                                    c"i",
                                                    c"SignedMulHighAndAdd32(j, j, i)",
                                                    c"../../test/unittests/base/bits-unittest.cc",
                                                    253
                                                );
                                            }
                                            j_done = true;
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            expect_eq_2!(
                                Ptr::to(&mut i.wrapping_add(1)),
                                Ptr::to(&mut signed_mul_high_and_add32(1024 * 1024 * 1024, 4, i)),
                                i32,
                                i32,
                                c"i + 1",
                                c"SignedMulHighAndAdd32(1024 * 1024 * 1024, 4, i)",
                                c"../../test/unittests/base/bits-unittest.cc",
                                255
                            );
                        }
                        i_done = true;
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_SIGNED_MUL_HIGH_AND_ADD32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_signed_mul_high_and_add32_test_test_info() {
    *BITS_SIGNED_MUL_HIGH_AND_ADD32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"SignedMulHighAndAdd32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    249,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 249),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                249,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsSignedMulHighAndAdd32Test>(
                    TestFactoryImpl::<BitsSignedMulHighAndAdd32Test>::new_bits_signed_mul_high_and_add32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsSignedMulHighAndAdd32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_SIGNED_MUL_HIGH_AND_ADD32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsSignedMulHighAndAdd32TestVtable {
    pub destroy: unsafe fn(*mut BitsSignedMulHighAndAdd32Test),
    pub delete: unsafe fn(*mut BitsSignedMulHighAndAdd32Test),
    pub set_up: unsafe fn(*mut BitsSignedMulHighAndAdd32Test),
    pub tear_down: unsafe fn(*mut BitsSignedMulHighAndAdd32Test),
    pub test_body: unsafe fn(*mut BitsSignedMulHighAndAdd32Test),
    pub setup: unsafe fn(*mut BitsSignedMulHighAndAdd32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_SIGNED_MUL_HIGH_AND_ADD32_TEST_VTABLE: rt::Const<(rt::VTable<BitsSignedMulHighAndAdd32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsSignedMulHighAndAdd32TestVtable {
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
pub struct BitsSignedDiv32Test {
    pub base: Test,
}

rt::derives!(BitsSignedDiv32Test, base: Test);

impl BitsSignedDiv32Test {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut i32::MIN),
            Ptr::to(&mut signed_div32(i32::MIN, -1)),
            i32,
            i32,
            c"std::numeric_limits<int32_t>::min()",
            c"SignedDiv32(std::numeric_limits<int32_t>::min(), -1)",
            c"../../test/unittests/base/bits-unittest.cc",
            262
        );
        expect_eq!(
            Ptr::to(&mut i32::MAX),
            Ptr::to(&mut signed_div32(i32::MAX, 1)),
            i32,
            i32,
            c"std::numeric_limits<int32_t>::max()",
            c"SignedDiv32(std::numeric_limits<int32_t>::max(), 1)",
            c"../../test/unittests/base/bits-unittest.cc",
            264
        );
        let mut i_i: i32 = 0;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            265,
                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"i\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(i),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !i_done {
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut signed_div32(i, 0)),
                            i32,
                            i32,
                            c"0",
                            c"SignedDiv32(i, 0)",
                            c"../../test/unittests/base/bits-unittest.cc",
                            266
                        );
                        let mut j_i: i32 = 1;
                        while j_i <= i {
                            let mut j_done = false;
                            while !j_done {
                                let j = j_i;
                                while !j_done {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::object!(t = Message::construct());
                                        gtest_trace_2.construct_message(
                                            c"../../test/unittests/base/bits-unittest.cc".p(),
                                            267,
                                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"j\0")))
                                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                .shl(j),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !j_done {
                                        {
                                            expect_eq!(
                                                Ptr::to(&mut 1),
                                                Ptr::to(&mut signed_div32(j, j)),
                                                i32,
                                                i32,
                                                c"1",
                                                c"SignedDiv32(j, j)",
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                268
                                            );
                                            expect_eq!(
                                                Ptr::to(&mut rt::div(i, j)),
                                                Ptr::to(&mut signed_div32(i, j)),
                                                i32,
                                                i32,
                                                c"i / j",
                                                c"SignedDiv32(i, j)",
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                269
                                            );
                                            expect_eq_2!(
                                                Ptr::to(&mut rt::div(i.wrapping_neg(), j)),
                                                Ptr::to(&mut signed_div32(i, j.wrapping_neg())),
                                                i32,
                                                i32,
                                                c"-i / j",
                                                c"SignedDiv32(i, -j)",
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                270
                                            );
                                        }
                                        j_done = true;
                                    }
                                }
                            }
                            j_i = j_i.wrapping_add(1);
                        }
                        i_done = true;
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_SIGNED_DIV32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_signed_div32_test_test_info() {
    *BITS_SIGNED_DIV32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"SignedDiv32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    260,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 260),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                260,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsSignedDiv32Test>(
                    TestFactoryImpl::<BitsSignedDiv32Test>::new_bits_signed_div32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsSignedDiv32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_SIGNED_DIV32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsSignedDiv32TestVtable {
    pub destroy: unsafe fn(*mut BitsSignedDiv32Test),
    pub delete: unsafe fn(*mut BitsSignedDiv32Test),
    pub set_up: unsafe fn(*mut BitsSignedDiv32Test),
    pub tear_down: unsafe fn(*mut BitsSignedDiv32Test),
    pub test_body: unsafe fn(*mut BitsSignedDiv32Test),
    pub setup: unsafe fn(*mut BitsSignedDiv32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_SIGNED_DIV32_TEST_VTABLE: rt::Const<(rt::VTable<BitsSignedDiv32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsSignedDiv32TestVtable {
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
pub struct BitsSignedMod32Test {
    pub base: Test,
}

rt::derives!(BitsSignedMod32Test, base: Test);

impl BitsSignedMod32Test {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut signed_mod32(i32::MIN, -1)),
            i32,
            i32,
            c"0",
            c"SignedMod32(std::numeric_limits<int32_t>::min(), -1)",
            c"../../test/unittests/base/bits-unittest.cc",
            277
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut signed_mod32(i32::MAX, 1)),
            i32,
            i32,
            c"0",
            c"SignedMod32(std::numeric_limits<int32_t>::max(), 1)",
            c"../../test/unittests/base/bits-unittest.cc",
            278
        );
        let mut i_i: i32 = 0;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            279,
                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"i\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(i),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !i_done {
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut signed_mod32(i, 0)),
                            i32,
                            i32,
                            c"0",
                            c"SignedMod32(i, 0)",
                            c"../../test/unittests/base/bits-unittest.cc",
                            280
                        );
                        let mut j_i: i32 = 1;
                        while j_i <= i {
                            let mut j_done = false;
                            while !j_done {
                                let j = j_i;
                                while !j_done {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::object!(t = Message::construct());
                                        gtest_trace_2.construct_message(
                                            c"../../test/unittests/base/bits-unittest.cc".p(),
                                            281,
                                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"j\0")))
                                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                .shl(j),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !j_done {
                                        {
                                            expect_eq!(
                                                Ptr::to(&mut 0),
                                                Ptr::to(&mut signed_mod32(j, j)),
                                                i32,
                                                i32,
                                                c"0",
                                                c"SignedMod32(j, j)",
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                282
                                            );
                                            expect_eq!(
                                                Ptr::to(&mut rt::rem(i, j)),
                                                Ptr::to(&mut signed_mod32(i, j)),
                                                i32,
                                                i32,
                                                c"i % j",
                                                c"SignedMod32(i, j)",
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                283
                                            );
                                            expect_eq_2!(
                                                Ptr::to(&mut rt::rem(i, j)),
                                                Ptr::to(&mut signed_mod32(i, j.wrapping_neg())),
                                                i32,
                                                i32,
                                                c"i % j",
                                                c"SignedMod32(i, -j)",
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                284
                                            );
                                        }
                                        j_done = true;
                                    }
                                }
                            }
                            j_i = j_i.wrapping_add(1);
                        }
                        i_done = true;
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_SIGNED_MOD32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_signed_mod32_test_test_info() {
    *BITS_SIGNED_MOD32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"SignedMod32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    276,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 276),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                276,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsSignedMod32Test>(
                    TestFactoryImpl::<BitsSignedMod32Test>::new_bits_signed_mod32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsSignedMod32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_SIGNED_MOD32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsSignedMod32TestVtable {
    pub destroy: unsafe fn(*mut BitsSignedMod32Test),
    pub delete: unsafe fn(*mut BitsSignedMod32Test),
    pub set_up: unsafe fn(*mut BitsSignedMod32Test),
    pub tear_down: unsafe fn(*mut BitsSignedMod32Test),
    pub test_body: unsafe fn(*mut BitsSignedMod32Test),
    pub setup: unsafe fn(*mut BitsSignedMod32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_SIGNED_MOD32_TEST_VTABLE: rt::Const<(rt::VTable<BitsSignedMod32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsSignedMod32TestVtable {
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
pub struct BitsUnsignedAddOverflow32Test {
    pub base: Test,
}

rt::derives!(BitsUnsignedAddOverflow32Test, base: Test);

impl BitsUnsignedAddOverflow32Test {
    pub unsafe fn test_body(&self) {
        let mut val: u32 = 0;
        expect_false!(
            unsigned_add_overflow32(0, 0, val.p()),
            c"../../test/unittests/base/bits-unittest.cc",
            c"UnsignedAddOverflow32(0, 0, &val)",
            292
        );
        expect_eq_3!(Ptr::to(&mut 0), val.p(), c"0u", c"val", c"../../test/unittests/base/bits-unittest.cc", 293);
        expect_true!(
            unsigned_add_overflow32(u32::MAX, 1, val.p()),
            c"../../test/unittests/base/bits-unittest.cc",
            c"UnsignedAddOverflow32(std::numeric_limits<uint32_t>::max(), 1u, &val)",
            295
        );
        expect_eq_3!(
            Ptr::to(&mut u32::MIN),
            val.p(),
            c"std::numeric_limits<uint32_t>::min()",
            c"val",
            c"../../test/unittests/base/bits-unittest.cc",
            296
        );
        expect_true!(
            unsigned_add_overflow32(u32::MAX, u32::MAX, val.p()),
            c"../../test/unittests/base/bits-unittest.cc",
            c"UnsignedAddOverflow32(std::numeric_limits<uint32_t>::max(), std::numeric_limits<uint32_t>::max(), &val)",
            299
        );
        let mut i_i: u32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            300,
                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"i\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(i),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !i_done {
                        let mut j_i: u32 = 1;
                        while j_i <= i {
                            let mut j_done = false;
                            while !j_done {
                                let j = j_i;
                                while !j_done {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::object!(t = Message::construct());
                                        gtest_trace_2.construct_message(
                                            c"../../test/unittests/base/bits-unittest.cc".p(),
                                            301,
                                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"j\0")))
                                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                .shl(j),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !j_done {
                                        {
                                            expect_false!(
                                                unsigned_add_overflow32(i, j, val.p()),
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                c"UnsignedAddOverflow32(i, j, &val)",
                                                302
                                            );
                                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"i + j".p(), c"val".p(), Ptr::to(&mut i.wrapping_add(j)), val.p()));
                                            if !gtest_ar.to_bool() {
                                                rt::object!(t = Message::construct());
                                                rt::object!(
                                                    t_2 = AssertHelper::construct(
                                                        TestPartResultType::NonFatalFailure,
                                                        c"../../test/unittests/base/bits-unittest.cc".p(),
                                                        303,
                                                        gtest_ar.failure_message()
                                                    )
                                                );
                                                t_2.assign(t);
                                            }
                                        }
                                        j_done = true;
                                    }
                                }
                            }
                            j_i = j_i.wrapping_add(1);
                        }
                        i_done = true;
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_UNSIGNED_ADD_OVERFLOW32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_unsigned_add_overflow32_test_test_info() {
    *BITS_UNSIGNED_ADD_OVERFLOW32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"UnsignedAddOverflow32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    290,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 290),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                290,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsUnsignedAddOverflow32Test>(
                    TestFactoryImpl::<BitsUnsignedAddOverflow32Test>::new_bits_unsigned_add_overflow32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsUnsignedAddOverflow32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_UNSIGNED_ADD_OVERFLOW32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsUnsignedAddOverflow32TestVtable {
    pub destroy: unsafe fn(*mut BitsUnsignedAddOverflow32Test),
    pub delete: unsafe fn(*mut BitsUnsignedAddOverflow32Test),
    pub set_up: unsafe fn(*mut BitsUnsignedAddOverflow32Test),
    pub tear_down: unsafe fn(*mut BitsUnsignedAddOverflow32Test),
    pub test_body: unsafe fn(*mut BitsUnsignedAddOverflow32Test),
    pub setup: unsafe fn(*mut BitsUnsignedAddOverflow32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_UNSIGNED_ADD_OVERFLOW32_TEST_VTABLE: rt::Const<(rt::VTable<BitsUnsignedAddOverflow32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsUnsignedAddOverflow32TestVtable {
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
pub struct BitsUnsignedDiv32Test {
    pub base: Test,
}

rt::derives!(BitsUnsignedDiv32Test, base: Test);

impl BitsUnsignedDiv32Test {
    pub unsafe fn test_body(&self) {
        let mut i_i: u32 = 0;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            310,
                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"i\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(i),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !i_done {
                        expect_eq_3!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut unsigned_div32(i, 0)),
                            c"0u",
                            c"UnsignedDiv32(i, 0)",
                            c"../../test/unittests/base/bits-unittest.cc",
                            311
                        );
                        let mut j_i = i.wrapping_add(1);
                        while j_i <= 100 {
                            let mut j_done = false;
                            while !j_done {
                                let j = j_i;
                                while !j_done {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::object!(t = Message::construct());
                                        gtest_trace_2.construct_message(
                                            c"../../test/unittests/base/bits-unittest.cc".p(),
                                            312,
                                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"j\0")))
                                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                .shl(j),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !j_done {
                                        {
                                            expect_eq_3!(
                                                Ptr::to(&mut 1),
                                                Ptr::to(&mut unsigned_div32(j, j)),
                                                c"1u",
                                                c"UnsignedDiv32(j, j)",
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                313
                                            );
                                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"i / j".p(), c"UnsignedDiv32(i, j)".p(), Ptr::to(&mut rt::div(i, j)), Ptr::to(&mut unsigned_div32(i, j))));
                                            if !gtest_ar.to_bool() {
                                                rt::object!(t = Message::construct());
                                                rt::object!(
                                                    t_2 = AssertHelper::construct(
                                                        TestPartResultType::NonFatalFailure,
                                                        c"../../test/unittests/base/bits-unittest.cc".p(),
                                                        314,
                                                        gtest_ar.failure_message()
                                                    )
                                                );
                                                t_2.assign(t);
                                            }
                                        }
                                        j_done = true;
                                    }
                                }
                            }
                            j_i += 1;
                        }
                        i_done = true;
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_UNSIGNED_DIV32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_unsigned_div32_test_test_info() {
    *BITS_UNSIGNED_DIV32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"UnsignedDiv32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    309,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 309),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                309,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsUnsignedDiv32Test>(TestFactoryImpl::<
                    BitsUnsignedDiv32Test,
                >::new_bits_unsigned_div32_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsUnsignedDiv32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_UNSIGNED_DIV32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsUnsignedDiv32TestVtable {
    pub destroy: unsafe fn(*mut BitsUnsignedDiv32Test),
    pub delete: unsafe fn(*mut BitsUnsignedDiv32Test),
    pub set_up: unsafe fn(*mut BitsUnsignedDiv32Test),
    pub tear_down: unsafe fn(*mut BitsUnsignedDiv32Test),
    pub test_body: unsafe fn(*mut BitsUnsignedDiv32Test),
    pub setup: unsafe fn(*mut BitsUnsignedDiv32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_UNSIGNED_DIV32_TEST_VTABLE: rt::Const<(rt::VTable<BitsUnsignedDiv32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsUnsignedDiv32TestVtable {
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
pub struct BitsUnsignedMod32Test {
    pub base: Test,
}

rt::derives!(BitsUnsignedMod32Test, base: Test);

impl BitsUnsignedMod32Test {
    pub unsafe fn test_body(&self) {
        let mut i_i: u32 = 0;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            321,
                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"i\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(i),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !i_done {
                        expect_eq_3!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut unsigned_mod32(i, 0)),
                            c"0u",
                            c"UnsignedMod32(i, 0)",
                            c"../../test/unittests/base/bits-unittest.cc",
                            322
                        );
                        let mut j_i = i.wrapping_add(1);
                        while j_i <= 100 {
                            let mut j_done = false;
                            while !j_done {
                                let j = j_i;
                                while !j_done {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::object!(t = Message::construct());
                                        gtest_trace_2.construct_message(
                                            c"../../test/unittests/base/bits-unittest.cc".p(),
                                            323,
                                            t.shl_i8_array::<2>(Ptr::new(rt::literal(b"j\0")))
                                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                .shl(j),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !j_done {
                                        {
                                            expect_eq_3!(
                                                Ptr::to(&mut 0),
                                                Ptr::to(&mut unsigned_mod32(j, j)),
                                                c"0u",
                                                c"UnsignedMod32(j, j)",
                                                c"../../test/unittests/base/bits-unittest.cc",
                                                324
                                            );
                                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"i % j".p(), c"UnsignedMod32(i, j)".p(), Ptr::to(&mut rt::rem(i, j)), Ptr::to(&mut unsigned_mod32(i, j))));
                                            if !gtest_ar.to_bool() {
                                                rt::object!(t = Message::construct());
                                                rt::object!(
                                                    t_2 = AssertHelper::construct(
                                                        TestPartResultType::NonFatalFailure,
                                                        c"../../test/unittests/base/bits-unittest.cc".p(),
                                                        325,
                                                        gtest_ar.failure_message()
                                                    )
                                                );
                                                t_2.assign(t);
                                            }
                                        }
                                        j_done = true;
                                    }
                                }
                            }
                            j_i += 1;
                        }
                        i_done = true;
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_UNSIGNED_MOD32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bits_unsigned_mod32_test_test_info() {
    *BITS_UNSIGNED_MOD32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Bits".p(), rt::zeroed!(allocator<i8>))).0),
            c"UnsignedMod32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/bits-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    320,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bits-unittest.cc".p(), 320),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".p(),
                320,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitsUnsignedMod32Test>(TestFactoryImpl::<
                    BitsUnsignedMod32Test,
                >::new_bits_unsigned_mod32_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitsUnsignedMod32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BITS_UNSIGNED_MOD32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsUnsignedMod32TestVtable {
    pub destroy: unsafe fn(*mut BitsUnsignedMod32Test),
    pub delete: unsafe fn(*mut BitsUnsignedMod32Test),
    pub set_up: unsafe fn(*mut BitsUnsignedMod32Test),
    pub tear_down: unsafe fn(*mut BitsUnsignedMod32Test),
    pub test_body: unsafe fn(*mut BitsUnsignedMod32Test),
    pub setup: unsafe fn(*mut BitsUnsignedMod32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BITS_UNSIGNED_MOD32_TEST_VTABLE: rt::Const<(rt::VTable<BitsUnsignedMod32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitsUnsignedMod32TestVtable {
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
