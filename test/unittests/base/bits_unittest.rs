// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/bits-unittest.cc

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
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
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
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
pub struct BitsCountPopulation8Test {
    pub base: Test,
}

impl BitsCountPopulation8Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CountPopulation(uint8_t{0})".as_ptr(),
                &0,
                &count_population_u8(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        22,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountPopulation(uint8_t{1})".as_ptr(),
                &1,
                &count_population_u8(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"CountPopulation(uint8_t{0x11})".as_ptr(),
                &2,
                &count_population_u8(0x11),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountPopulation(uint8_t{0x0F})".as_ptr(),
                &4,
                &count_population_u8(0x0F),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"6u".as_ptr(),
                c"CountPopulation(uint8_t{0x3F})".as_ptr(),
                &6,
                &count_population_u8(0x3F),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"8u".as_ptr(),
                c"CountPopulation(uint8_t{0xFF})".as_ptr(),
                &8,
                &count_population_u8(0xFF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        27,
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
        rt::temp!(t_4, UniquePtrBitsCountPopulation8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CountPopulation8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                21,
            ),
            UniquePtrBitsCountPopulation8Test::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<BitsCountPopulation8Test>>(TestFactoryImplVtable::<
                        BitsCountPopulation8Test,
                    >::new_bits_count_population8_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsCountPopulation8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_COUNT_POPULATION8_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsCountPopulation8TestVtable {
            destroy: BitsCountPopulation8Test::destroy,
            delete: |p0| unsafe {
                BitsCountPopulation8Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsCountPopulation8Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountPopulation16Test {
    pub base: Test,
}

impl BitsCountPopulation16Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CountPopulation(uint16_t{0})".as_ptr(),
                &0,
                &count_population_u16(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountPopulation(uint16_t{1})".as_ptr(),
                &1,
                &count_population_u16(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountPopulation(uint16_t{0x1111})".as_ptr(),
                &4,
                &count_population_u16(0x1111),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"8u".as_ptr(),
                c"CountPopulation(uint16_t{0xF0F0})".as_ptr(),
                &8,
                &count_population_u16(0xF0F0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"12u".as_ptr(),
                c"CountPopulation(uint16_t{0xF0FF})".as_ptr(),
                &12,
                &count_population_u16(0xF0FF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"CountPopulation(uint16_t{0xFFFF})".as_ptr(),
                &16,
                &count_population_u16(0xFFFF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BITS_COUNT_POPULATION16_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_count_population16_test_test_info() {
    *BITS_COUNT_POPULATION16_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrBitsCountPopulation16Test);
            <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"CountPopulation16".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        30,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                    30,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                    30,
                ),
                UniquePtrBitsCountPopulation16Test::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<BitsCountPopulation16Test>>(
                        TestFactoryImplVtable::<BitsCountPopulation16Test>::new_bits_count_population16_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BitsCountPopulation16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_COUNT_POPULATION16_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsCountPopulation16TestVtable {
            destroy: BitsCountPopulation16Test::destroy,
            delete: |p0| unsafe {
                BitsCountPopulation16Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsCountPopulation16Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountPopulation32Test {
    pub base: Test,
}

impl BitsCountPopulation32Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CountPopulation(uint32_t{0})".as_ptr(),
                &0,
                &count_population_u32(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountPopulation(uint32_t{1})".as_ptr(),
                &1,
                &count_population_u32(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"8u".as_ptr(),
                c"CountPopulation(uint32_t{0x11111111})".as_ptr(),
                &8,
                &count_population_u32(0x11111111),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"CountPopulation(uint32_t{0xF0F0F0F0})".as_ptr(),
                &16,
                &count_population_u32(0xF0F0F0F0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"24u".as_ptr(),
                c"CountPopulation(uint32_t{0xFFF0F0FF})".as_ptr(),
                &24,
                &count_population_u32(0xFFF0F0FF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"32u".as_ptr(),
                c"CountPopulation(uint32_t{0xFFFFFFFF})".as_ptr(),
                &32,
                &count_population_u32(0xFFFFFFFF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BITS_COUNT_POPULATION32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_count_population32_test_test_info() {
    *BITS_COUNT_POPULATION32_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrBitsCountPopulation32Test);
            <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"CountPopulation32".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        39,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                    39,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                    39,
                ),
                UniquePtrBitsCountPopulation32Test::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<BitsCountPopulation32Test>>(
                        TestFactoryImplVtable::<BitsCountPopulation32Test>::new_bits_count_population32_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BitsCountPopulation32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_COUNT_POPULATION32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsCountPopulation32TestVtable {
            destroy: BitsCountPopulation32Test::destroy,
            delete: |p0| unsafe {
                BitsCountPopulation32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsCountPopulation32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountPopulation64Test {
    pub base: Test,
}

impl BitsCountPopulation64Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CountPopulation(uint64_t{0})".as_ptr(),
                &0,
                &count_population_usize(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountPopulation(uint64_t{1})".as_ptr(),
                &1,
                &count_population_usize(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"CountPopulation(uint64_t{0x8000000000000001})".as_ptr(),
                &2,
                &count_population_usize(0x8000000000000001),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"8u".as_ptr(),
                c"CountPopulation(uint64_t{0x11111111})".as_ptr(),
                &8,
                &count_population_usize(0x11111111),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"CountPopulation(uint64_t{0xF0F0F0F0})".as_ptr(),
                &16,
                &count_population_usize(0xF0F0F0F0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"24u".as_ptr(),
                c"CountPopulation(uint64_t{0xFFF0F0FF})".as_ptr(),
                &24,
                &count_population_usize(0xFFF0F0FF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"32u".as_ptr(),
                c"CountPopulation(uint64_t{0xFFFFFFFF})".as_ptr(),
                &32,
                &count_population_usize(0xFFFFFFFF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"CountPopulation(uint64_t{0x1111111111111111})".as_ptr(),
                &16,
                &count_population_usize(0x1111111111111111),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"32u".as_ptr(),
                c"CountPopulation(uint64_t{0xF0F0F0F0F0F0F0F0})".as_ptr(),
                &32,
                &count_population_usize(0xF0F0F0F0F0F0F0F0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"48u".as_ptr(),
                c"CountPopulation(uint64_t{0xFFF0F0FFFFF0F0FF})".as_ptr(),
                &48,
                &count_population_usize(0xFFF0F0FFFFF0F0FF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"64u".as_ptr(),
                c"CountPopulation(uint64_t{0xFFFFFFFFFFFFFFFF})".as_ptr(),
                &64,
                &count_population_usize(0xFFFFFFFFFFFFFFFF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BITS_COUNT_POPULATION64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_count_population64_test_test_info() {
    *BITS_COUNT_POPULATION64_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrBitsCountPopulation64Test);
            <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"CountPopulation64".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        48,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                    48,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                    48,
                ),
                UniquePtrBitsCountPopulation64Test::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<BitsCountPopulation64Test>>(
                        TestFactoryImplVtable::<BitsCountPopulation64Test>::new_bits_count_population64_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BitsCountPopulation64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_COUNT_POPULATION64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsCountPopulation64TestVtable {
            destroy: BitsCountPopulation64Test::destroy,
            delete: |p0| unsafe {
                BitsCountPopulation64Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsCountPopulation64Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountLeadingZeros16Test {
    pub base: Test,
}

impl BitsCountLeadingZeros16Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"CountLeadingZeros(uint16_t{0})".as_ptr(),
                &16,
                &count_leading_zeros_u16(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"15u".as_ptr(),
                c"CountLeadingZeros(uint16_t{1})".as_ptr(),
                &15,
                &count_leading_zeros_u16(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut shift_i: u16 = 0;
        while shift_i <= 15 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                65,
                                Message::shl::<u16>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare_u32(
                                    &raw mut gtest_ar,
                                    c"15u - shift".as_ptr(),
                                    c"CountLeadingZeros(static_cast<uint16_t>(1 << shift))".as_ptr(),
                                    &15u32.wrapping_sub(shift as u32),
                                    &count_leading_zeros_u16(1i32.wrapping_shl(shift as u32) as u16),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            67,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountLeadingZeros(uint16_t{0x0F0F})".as_ptr(),
                &4,
                &count_leading_zeros_u16(0x0F0F),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BITS_COUNT_LEADING_ZEROS16_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_count_leading_zeros16_test_test_info() {
    *BITS_COUNT_LEADING_ZEROS16_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsCountLeadingZeros16Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CountLeadingZeros16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrBitsCountLeadingZeros16Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsCountLeadingZeros16Test>>(
                    TestFactoryImplVtable::<BitsCountLeadingZeros16Test>::new_bits_count_leading_zeros16_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsCountLeadingZeros16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_COUNT_LEADING_ZEROS16_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsCountLeadingZeros16TestVtable {
            destroy: BitsCountLeadingZeros16Test::destroy,
            delete: |p0| unsafe {
                BitsCountLeadingZeros16Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsCountLeadingZeros16Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountLeadingZeros32Test {
    pub base: Test,
}

impl BitsCountLeadingZeros32Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"32u".as_ptr(),
                c"CountLeadingZeros(uint32_t{0})".as_ptr(),
                &32,
                &count_leading_zeros_u32(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"31u".as_ptr(),
                c"CountLeadingZeros(uint32_t{1})".as_ptr(),
                &31,
                &count_leading_zeros_u32(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                75,
                                Message::shl::<u32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare_u32(
                                    &raw mut gtest_ar,
                                    c"31u - shift".as_ptr(),
                                    c"CountLeadingZeros(uint32_t{1} << shift)".as_ptr(),
                                    &31u32.wrapping_sub(shift),
                                    &count_leading_zeros_u32(1u32.wrapping_shl(shift)),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            76,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountLeadingZeros(uint32_t{0x0F0F0F0F})".as_ptr(),
                &4,
                &count_leading_zeros_u32(0x0F0F0F0F),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BITS_COUNT_LEADING_ZEROS32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_count_leading_zeros32_test_test_info() {
    *BITS_COUNT_LEADING_ZEROS32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsCountLeadingZeros32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CountLeadingZeros32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    72,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                72,
            ),
            UniquePtrBitsCountLeadingZeros32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsCountLeadingZeros32Test>>(
                    TestFactoryImplVtable::<BitsCountLeadingZeros32Test>::new_bits_count_leading_zeros32_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsCountLeadingZeros32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_COUNT_LEADING_ZEROS32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsCountLeadingZeros32TestVtable {
            destroy: BitsCountLeadingZeros32Test::destroy,
            delete: |p0| unsafe {
                BitsCountLeadingZeros32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsCountLeadingZeros32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountLeadingZeros64Test {
    pub base: Test,
}

impl BitsCountLeadingZeros64Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"64u".as_ptr(),
                c"CountLeadingZeros(uint64_t{0})".as_ptr(),
                &64,
                &count_leading_zeros_usize(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"63u".as_ptr(),
                c"CountLeadingZeros(uint64_t{1})".as_ptr(),
                &63,
                &count_leading_zeros_usize(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                84,
                                Message::shl::<u32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare_u32(
                                    &raw mut gtest_ar,
                                    c"63u - shift".as_ptr(),
                                    c"CountLeadingZeros(uint64_t{1} << shift)".as_ptr(),
                                    &63u32.wrapping_sub(shift),
                                    &count_leading_zeros_usize(1usize.wrapping_shl(shift)),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            85,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"36u".as_ptr(),
                c"CountLeadingZeros(uint64_t{0x0F0F0F0F})".as_ptr(),
                &36,
                &count_leading_zeros_usize(0x0F0F0F0F),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountLeadingZeros(uint64_t{0x0F0F0F0F00000000})".as_ptr(),
                &4,
                &count_leading_zeros_usize(0x0F0F0F0F00000000),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BITS_COUNT_LEADING_ZEROS64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_count_leading_zeros64_test_test_info() {
    *BITS_COUNT_LEADING_ZEROS64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsCountLeadingZeros64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CountLeadingZeros64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                81,
            ),
            UniquePtrBitsCountLeadingZeros64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsCountLeadingZeros64Test>>(
                    TestFactoryImplVtable::<BitsCountLeadingZeros64Test>::new_bits_count_leading_zeros64_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsCountLeadingZeros64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_COUNT_LEADING_ZEROS64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsCountLeadingZeros64TestVtable {
            destroy: BitsCountLeadingZeros64Test::destroy,
            delete: |p0| unsafe {
                BitsCountLeadingZeros64Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsCountLeadingZeros64Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountTrailingZeros16Test {
    pub base: Test,
}

impl BitsCountTrailingZeros16Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"CountTrailingZeros(uint16_t{0})".as_ptr(),
                &16,
                &count_trailing_zeros(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        92,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"15u".as_ptr(),
                c"CountTrailingZeros(uint16_t{0x8000})".as_ptr(),
                &15,
                &count_trailing_zeros(0x8000),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut shift_i: u16 = 0;
        while shift_i <= 15 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                94,
                                Message::shl::<u16>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<u16, u32>(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"CountTrailingZeros(static_cast<uint16_t>(1 << shift))".as_ptr(),
                                    &raw const shift,
                                    &count_trailing_zeros(1i32.wrapping_shl(shift as u32) as u16),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            95,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountTrailingZeros(uint16_t{0xF0F0u})".as_ptr(),
                &4,
                &count_trailing_zeros(0xF0F0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BITS_COUNT_TRAILING_ZEROS16_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_count_trailing_zeros16_test_test_info() {
    *BITS_COUNT_TRAILING_ZEROS16_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsCountTrailingZeros16Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CountTrailingZeros16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                91,
            ),
            UniquePtrBitsCountTrailingZeros16Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsCountTrailingZeros16Test>>(
                    TestFactoryImplVtable::<BitsCountTrailingZeros16Test>::new_bits_count_trailing_zeros16_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsCountTrailingZeros16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_COUNT_TRAILING_ZEROS16_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsCountTrailingZeros16TestVtable {
            destroy: BitsCountTrailingZeros16Test::destroy,
            delete: |p0| unsafe {
                BitsCountTrailingZeros16Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsCountTrailingZeros16Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountTrailingZerosu32Test {
    pub base: Test,
}

impl BitsCountTrailingZerosu32Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"32u".as_ptr(),
                c"CountTrailingZeros(uint32_t{0})".as_ptr(),
                &32,
                &count_trailing_zeros_u32(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"31u".as_ptr(),
                c"CountTrailingZeros(uint32_t{0x80000000})".as_ptr(),
                &31,
                &count_trailing_zeros_u32(0x80000000),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                103,
                                Message::shl::<u32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare_u32(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"CountTrailingZeros(uint32_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &count_trailing_zeros_u32(1u32.wrapping_shl(shift)),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            104,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountTrailingZeros(uint32_t{0xF0F0F0F0u})".as_ptr(),
                &4,
                &count_trailing_zeros_u32(0xF0F0F0F0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BITS_COUNT_TRAILING_ZEROSU32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_count_trailing_zerosu32_test_test_info() {
    *BITS_COUNT_TRAILING_ZEROSU32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsCountTrailingZerosu32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CountTrailingZerosu32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                100,
            ),
            UniquePtrBitsCountTrailingZerosu32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsCountTrailingZerosu32Test>>(
                    TestFactoryImplVtable::<BitsCountTrailingZerosu32Test>::new_bits_count_trailing_zerosu32_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsCountTrailingZerosu32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_COUNT_TRAILING_ZEROSU32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsCountTrailingZerosu32TestVtable {
            destroy: BitsCountTrailingZerosu32Test::destroy,
            delete: |p0| unsafe {
                BitsCountTrailingZerosu32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsCountTrailingZerosu32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountTrailingZerosi32Test {
    pub base: Test,
}

impl BitsCountTrailingZerosi32Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"32u".as_ptr(),
                c"CountTrailingZeros(int32_t{0})".as_ptr(),
                &32,
                &count_trailing_zeros_i32(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                111,
                                Message::shl::<u32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare_u32(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"CountTrailingZeros(int32_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &count_trailing_zeros_i32(1i32.wrapping_shl(shift)),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            112,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountTrailingZeros(int32_t{0x70F0F0F0u})".as_ptr(),
                &4,
                &count_trailing_zeros_i32(0x70F0F0F0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"CountTrailingZeros(int32_t{-4})".as_ptr(),
                &2,
                &count_trailing_zeros_i32(-4),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CountTrailingZeros(int32_t{-1})".as_ptr(),
                &0,
                &count_trailing_zeros_i32(-1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BITS_COUNT_TRAILING_ZEROSI32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_count_trailing_zerosi32_test_test_info() {
    *BITS_COUNT_TRAILING_ZEROSI32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsCountTrailingZerosi32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CountTrailingZerosi32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrBitsCountTrailingZerosi32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsCountTrailingZerosi32Test>>(
                    TestFactoryImplVtable::<BitsCountTrailingZerosi32Test>::new_bits_count_trailing_zerosi32_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsCountTrailingZerosi32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_COUNT_TRAILING_ZEROSI32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsCountTrailingZerosi32TestVtable {
            destroy: BitsCountTrailingZerosi32Test::destroy,
            delete: |p0| unsafe {
                BitsCountTrailingZerosi32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsCountTrailingZerosi32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsCountTrailingZeros64Test {
    pub base: Test,
}

impl BitsCountTrailingZeros64Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"64u".as_ptr(),
                c"CountTrailingZeros(uint64_t{0})".as_ptr(),
                &64,
                &bits::count_trailing_zeros(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"63u".as_ptr(),
                c"CountTrailingZeros(uint64_t{0x8000000000000000})".as_ptr(),
                &63,
                &bits::count_trailing_zeros(0x8000000000000000),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                122,
                                Message::shl::<u32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare_u32(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"CountTrailingZeros(uint64_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &bits::count_trailing_zeros(1usize.wrapping_shl(shift)),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            123,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountTrailingZeros(uint64_t{0xF0F0F0F0})".as_ptr(),
                &4,
                &bits::count_trailing_zeros(0xF0F0F0F0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"36u".as_ptr(),
                c"CountTrailingZeros(uint64_t{0xF0F0F0F000000000})".as_ptr(),
                &36,
                &bits::count_trailing_zeros(0xF0F0F0F000000000),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BITS_COUNT_TRAILING_ZEROS64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_count_trailing_zeros64_test_test_info() {
    *BITS_COUNT_TRAILING_ZEROS64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsCountTrailingZeros64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CountTrailingZeros64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    119,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                119,
            ),
            UniquePtrBitsCountTrailingZeros64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsCountTrailingZeros64Test>>(
                    TestFactoryImplVtable::<BitsCountTrailingZeros64Test>::new_bits_count_trailing_zeros64_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsCountTrailingZeros64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_COUNT_TRAILING_ZEROS64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsCountTrailingZeros64TestVtable {
            destroy: BitsCountTrailingZeros64Test::destroy,
            delete: |p0| unsafe {
                BitsCountTrailingZeros64Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsCountTrailingZeros64Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsIsPowerOfTwo32Test {
    pub base: Test,
}

impl BitsIsPowerOfTwo32Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_power_of_two_u32(0)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        130,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPowerOfTwo(0U)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                131,
                                Message::shl::<u32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(is_power_of_two_u32(
                                            1u32.wrapping_shl(shift)
                                        )),
                                        expected_result: true
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::NonFatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            132,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo(1U << shift)".as_ptr(),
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
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(is_power_of_two_u32(
                                            1u32.wrapping_shl(shift).wrapping_add(5)
                                        )),
                                        expected_result: false
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::NonFatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            133,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo((1U << shift) + 5U)".as_ptr(),
                                                    c"true".as_ptr(),
                                                    c"false".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                }
                            }
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(is_power_of_two_u32(
                                            !1u32.wrapping_shl(shift)
                                        )),
                                        expected_result: false
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::NonFatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            134,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo(~(1U << shift))".as_ptr(),
                                                    c"true".as_ptr(),
                                                    c"false".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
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
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                136,
                                Message::shl::<u32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(is_power_of_two_u32(
                                            1u32.wrapping_shl(shift).wrapping_sub(1)
                                        )),
                                        expected_result: false
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::NonFatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            137,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo((1U << shift) - 1U)".as_ptr(),
                                                    c"true".as_ptr(),
                                                    c"false".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i += 1;
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_power_of_two_u32(0xFFFFFFFF)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPowerOfTwo(0xFFFFFFFF)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static BITS_IS_POWER_OF_TWO32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_is_power_of_two32_test_test_info() {
    *BITS_IS_POWER_OF_TWO32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsIsPowerOfTwo32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsPowerOfTwo32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                129,
            ),
            UniquePtrBitsIsPowerOfTwo32Test::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<BitsIsPowerOfTwo32Test>>(TestFactoryImplVtable::<
                        BitsIsPowerOfTwo32Test,
                    >::new_bits_is_power_of_two32_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsIsPowerOfTwo32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_IS_POWER_OF_TWO32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsIsPowerOfTwo32TestVtable {
            destroy: BitsIsPowerOfTwo32Test::destroy,
            delete: |p0| unsafe {
                BitsIsPowerOfTwo32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsIsPowerOfTwo32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsIsPowerOfTwo64Test {
    pub base: Test,
}

impl BitsIsPowerOfTwo64Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_power_of_two_usize(0)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        143,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPowerOfTwo(uint64_t{0})".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                144,
                                Message::shl::<u32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(is_power_of_two_usize(
                                            1usize.wrapping_shl(shift)
                                        )),
                                        expected_result: true
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::NonFatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            145,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo(uint64_t{1} << shift)".as_ptr(),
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
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(is_power_of_two_usize(
                                            1usize.wrapping_shl(shift).wrapping_add(5)
                                        )),
                                        expected_result: false
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::NonFatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            146,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo((uint64_t{1} << shift) + 5U)".as_ptr(),
                                                    c"true".as_ptr(),
                                                    c"false".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                }
                            }
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(is_power_of_two_usize(
                                            !1usize.wrapping_shl(shift)
                                        )),
                                        expected_result: false
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::NonFatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            147,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo(~(uint64_t{1} << shift))".as_ptr(),
                                                    c"true".as_ptr(),
                                                    c"false".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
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
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                149,
                                Message::shl::<u32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(is_power_of_two_usize(
                                            1usize.wrapping_shl(shift).wrapping_sub(1)
                                        )),
                                        expected_result: false
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::NonFatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            150,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo((uint64_t{1} << shift) - 1U)".as_ptr(),
                                                    c"true".as_ptr(),
                                                    c"false".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i += 1;
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_power_of_two_usize(0xFFFFFFFFFFFFFFFF)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPowerOfTwo(uint64_t{0xFFFFFFFFFFFFFFFF})".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static BITS_IS_POWER_OF_TWO64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_is_power_of_two64_test_test_info() {
    *BITS_IS_POWER_OF_TWO64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsIsPowerOfTwo64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsPowerOfTwo64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    142,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                142,
            ),
            UniquePtrBitsIsPowerOfTwo64Test::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<BitsIsPowerOfTwo64Test>>(TestFactoryImplVtable::<
                        BitsIsPowerOfTwo64Test,
                    >::new_bits_is_power_of_two64_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsIsPowerOfTwo64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_IS_POWER_OF_TWO64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsIsPowerOfTwo64TestVtable {
            destroy: BitsIsPowerOfTwo64Test::destroy,
            delete: |p0| unsafe {
                BitsIsPowerOfTwo64Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsIsPowerOfTwo64Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsWhichPowerOfTwo32Test {
    pub base: Test,
}

impl BitsWhichPowerOfTwo32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut shift_i: i32 = 0;
        while shift_i <= 30 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                156,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"WhichPowerOfTwo(int32_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &which_power_of_two_i32(1i32.wrapping_shl(shift as u32)),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            157,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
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
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                159,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"WhichPowerOfTwo(uint32_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &which_power_of_two_u32(1u32.wrapping_shl(shift as u32)),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            160,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i += 1;
        }
    }
}

pub static BITS_WHICH_POWER_OF_TWO32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_which_power_of_two32_test_test_info() {
    *BITS_WHICH_POWER_OF_TWO32_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrBitsWhichPowerOfTwo32Test);
            <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"WhichPowerOfTwo32".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        155,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                    155,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                    155,
                ),
                UniquePtrBitsWhichPowerOfTwo32Test::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<BitsWhichPowerOfTwo32Test>>(
                        TestFactoryImplVtable::<BitsWhichPowerOfTwo32Test>::new_bits_which_power_of_two32_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BitsWhichPowerOfTwo32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_WHICH_POWER_OF_TWO32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsWhichPowerOfTwo32TestVtable {
            destroy: BitsWhichPowerOfTwo32Test::destroy,
            delete: |p0| unsafe {
                BitsWhichPowerOfTwo32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsWhichPowerOfTwo32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsWhichPowerOfTwo64Test {
    pub base: Test,
}

impl BitsWhichPowerOfTwo64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut shift_i: i32 = 0;
        while shift_i <= 62 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                165,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"WhichPowerOfTwo(int64_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &which_power_of_two_isize(1isize.wrapping_shl(shift as u32)),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            166,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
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
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                168,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"WhichPowerOfTwo(uint64_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &which_power_of_two(1usize.wrapping_shl(shift as u32)),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            169,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i += 1;
        }
    }
}

pub static BITS_WHICH_POWER_OF_TWO64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_which_power_of_two64_test_test_info() {
    *BITS_WHICH_POWER_OF_TWO64_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrBitsWhichPowerOfTwo64Test);
            <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"WhichPowerOfTwo64".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        164,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                    164,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                    164,
                ),
                UniquePtrBitsWhichPowerOfTwo64Test::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<BitsWhichPowerOfTwo64Test>>(
                        TestFactoryImplVtable::<BitsWhichPowerOfTwo64Test>::new_bits_which_power_of_two64_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BitsWhichPowerOfTwo64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_WHICH_POWER_OF_TWO64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsWhichPowerOfTwo64TestVtable {
            destroy: BitsWhichPowerOfTwo64Test::destroy,
            delete: |p0| unsafe {
                BitsWhichPowerOfTwo64Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsWhichPowerOfTwo64Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsRotateRight32Test {
    pub base: Test,
}

impl BitsRotateRight32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                175,
                                Message::shl::<u32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare_u32(
                                    &raw mut gtest_ar,
                                    c"0u".as_ptr(),
                                    c"RotateRight32(0u, shift)".as_ptr(),
                                    &0,
                                    &rotate_right32(0, shift),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            176,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"RotateRight32(1, 0)".as_ptr(),
                &1,
                &rotate_right32(1, 0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"RotateRight32(2, 1)".as_ptr(),
                &1,
                &rotate_right32(2, 1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0x80000000u".as_ptr(),
                c"RotateRight32(1, 1)".as_ptr(),
                &0x80000000,
                &rotate_right32(1, 1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BITS_ROTATE_RIGHT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_rotate_right32_test_test_info() {
    *BITS_ROTATE_RIGHT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsRotateRight32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RotateRight32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                174,
            ),
            UniquePtrBitsRotateRight32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsRotateRight32Test>>(TestFactoryImplVtable::<
                    BitsRotateRight32Test,
                >::new_bits_rotate_right32_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsRotateRight32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_ROTATE_RIGHT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsRotateRight32TestVtable {
            destroy: BitsRotateRight32Test::destroy,
            delete: |p0| unsafe {
                BitsRotateRight32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsRotateRight32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsRotateRight64Test {
    pub base: Test,
}

impl BitsRotateRight64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut shift_i: usize = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                185,
                                Message::shl::<usize>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"shift\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<u32, usize>(
                                    &raw mut gtest_ar,
                                    c"0u".as_ptr(),
                                    c"RotateRight64(0u, shift)".as_ptr(),
                                    &0,
                                    &rotate_right64(0, shift),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            186,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"RotateRight64(1, 0)".as_ptr(),
                &1,
                &rotate_right64(1, 0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        188,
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
                c"RotateRight64(2, 1)".as_ptr(),
                &1,
                &rotate_right64(2, 1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"uint64_t{0x8000000000000000}".as_ptr(),
                c"RotateRight64(1, 1)".as_ptr(),
                &0x8000000000000000,
                &rotate_right64(1, 1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BITS_ROTATE_RIGHT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_rotate_right64_test_test_info() {
    *BITS_ROTATE_RIGHT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsRotateRight64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RotateRight64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    184,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                184,
            ),
            UniquePtrBitsRotateRight64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsRotateRight64Test>>(TestFactoryImplVtable::<
                    BitsRotateRight64Test,
                >::new_bits_rotate_right64_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsRotateRight64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_ROTATE_RIGHT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsRotateRight64TestVtable {
            destroy: BitsRotateRight64Test::destroy,
            delete: |p0| unsafe {
                BitsRotateRight64Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsRotateRight64Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsSignedAddOverflow32Test {
    pub base: Test,
}

impl BitsSignedAddOverflow32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut val: i32 = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(signed_add_overflow32(0, 0, &raw mut val)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        196,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SignedAddOverflow32(0, 0, &val)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"0".as_ptr(), c"val".as_ptr(), &0, &raw const val);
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        197,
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
                    assertion_result: AssertionResult::from_bool(signed_add_overflow32(i32::MAX, 1, &raw mut val)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        199,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SignedAddOverflow32(std::numeric_limits<int32_t>::max(), 1, &val)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::min()".as_ptr(),
                c"val".as_ptr(),
                &i32::MIN,
                &raw const val,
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        200,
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
                    assertion_result: AssertionResult::from_bool(signed_add_overflow32(i32::MIN, -1, &raw mut val)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        202,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SignedAddOverflow32(std::numeric_limits<int32_t>::min(), -1, &val)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::max()".as_ptr(),
                c"val".as_ptr(),
                &i32::MAX,
                &raw const val,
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        203,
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
                    assertion_result: AssertionResult::from_bool(signed_add_overflow32(
                        i32::MAX,
                        i32::MAX,
                        &raw mut val
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        205,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"SignedAddOverflow32(std::numeric_limits<int32_t>::max(), std::numeric_limits<int32_t>::max(), &val)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"-2".as_ptr(), c"val".as_ptr(), &-2, &raw const val);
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut i_i: i32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                207,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<2>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"i\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    i,
                                ),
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
                                        {
                                            rt::local!(gtest_trace_2, ScopedTrace);
                                            {
                                                rt::temp!(t, Message);
                                                ScopedTrace::construct_message(
                                                    gtest_trace_2,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    208,
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<4>(
                                                            Message::shl_i8_array::<2>(
                                                                {
                                                                    Message::construct(t.p());
                                                                    t.live()
                                                                },
                                                                rt::literal(b"j\0"),
                                                            ),
                                                            rt::literal(b" = \0"),
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                            while !j_done {
                                                {
                                                    rt::scoped!(
                                                        AssertionResultExpectation,
                                                        gtest_are_ = AssertionResultExpectation {
                                                            assertion_result: AssertionResult::from_bool(
                                                                signed_add_overflow32(i, j, &raw mut val)
                                                            ),
                                                            expected_result: false
                                                        }
                                                    );
                                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                        {
                                                            rt::temp!(t, Message);
                                                            rt::temp!(t_2, basic_string<i8>);
                                                            rt::temp!(t_3, AssertHelper);
                                                            Message::construct(t.p());
                                                            let a = t.live() as *const Message;
                                                            AssertHelper::construct_string_view(
                                                                t_3.p(),
                                                                TestPartResultType::NonFatalFailure,
                                                                basic_string_view::<i8, CharTraitsI8> {
                                                                    __data:
                                                                        c"../../test/unittests/base/bits-unittest.cc"
                                                                            .as_ptr(),
                                                                    __size: 42,
                                                                    _of: std::marker::PhantomData,
                                                                },
                                                                209,
                                                                <basic_string<i8>>::to_string_view({
                                                                    get_bool_assertion_failure_message(
                                                                        t_2.p(),
                                                                        &raw const gtest_are_.assertion_result,
                                                                        c"SignedAddOverflow32(i, j, &val)".as_ptr(),
                                                                        c"true".as_ptr(),
                                                                        c"false".as_ptr(),
                                                                    );
                                                                    t_2.live()
                                                                }),
                                                            );
                                                            AssertHelper::assign(t_3.live(), a);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare::<i32, i32>(
                                                        &raw mut gtest_ar,
                                                        c"i + j".as_ptr(),
                                                        c"val".as_ptr(),
                                                        &i.wrapping_add(j),
                                                        &raw const val,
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                210,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_SIGNED_ADD_OVERFLOW32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_signed_add_overflow32_test_test_info() {
    *BITS_SIGNED_ADD_OVERFLOW32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsSignedAddOverflow32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SignedAddOverflow32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    194,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                194,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                194,
            ),
            UniquePtrBitsSignedAddOverflow32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsSignedAddOverflow32Test>>(
                    TestFactoryImplVtable::<BitsSignedAddOverflow32Test>::new_bits_signed_add_overflow32_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsSignedAddOverflow32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_SIGNED_ADD_OVERFLOW32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsSignedAddOverflow32TestVtable {
            destroy: BitsSignedAddOverflow32Test::destroy,
            delete: |p0| unsafe {
                BitsSignedAddOverflow32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsSignedAddOverflow32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsSignedSubOverflow32Test {
    pub base: Test,
}

impl BitsSignedSubOverflow32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut val: i32 = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(signed_sub_overflow32(0, 0, &raw mut val)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        218,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SignedSubOverflow32(0, 0, &val)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"0".as_ptr(), c"val".as_ptr(), &0, &raw const val);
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        219,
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
                    assertion_result: AssertionResult::from_bool(signed_sub_overflow32(i32::MIN, 1, &raw mut val)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SignedSubOverflow32(std::numeric_limits<int32_t>::min(), 1, &val)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::max()".as_ptr(),
                c"val".as_ptr(),
                &i32::MAX,
                &raw const val,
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        222,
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
                    assertion_result: AssertionResult::from_bool(signed_sub_overflow32(i32::MAX, -1, &raw mut val)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        224,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SignedSubOverflow32(std::numeric_limits<int32_t>::max(), -1, &val)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::min()".as_ptr(),
                c"val".as_ptr(),
                &i32::MIN,
                &raw const val,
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut i_i: i32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                226,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<2>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"i\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    i,
                                ),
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
                                        {
                                            rt::local!(gtest_trace_2, ScopedTrace);
                                            {
                                                rt::temp!(t, Message);
                                                ScopedTrace::construct_message(
                                                    gtest_trace_2,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    227,
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<4>(
                                                            Message::shl_i8_array::<2>(
                                                                {
                                                                    Message::construct(t.p());
                                                                    t.live()
                                                                },
                                                                rt::literal(b"j\0"),
                                                            ),
                                                            rt::literal(b" = \0"),
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                            while !j_done {
                                                {
                                                    rt::scoped!(
                                                        AssertionResultExpectation,
                                                        gtest_are_ = AssertionResultExpectation {
                                                            assertion_result: AssertionResult::from_bool(
                                                                signed_sub_overflow32(i, j, &raw mut val)
                                                            ),
                                                            expected_result: false
                                                        }
                                                    );
                                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                        {
                                                            rt::temp!(t, Message);
                                                            rt::temp!(t_2, basic_string<i8>);
                                                            rt::temp!(t_3, AssertHelper);
                                                            Message::construct(t.p());
                                                            let a = t.live() as *const Message;
                                                            AssertHelper::construct_string_view(
                                                                t_3.p(),
                                                                TestPartResultType::NonFatalFailure,
                                                                basic_string_view::<i8, CharTraitsI8> {
                                                                    __data:
                                                                        c"../../test/unittests/base/bits-unittest.cc"
                                                                            .as_ptr(),
                                                                    __size: 42,
                                                                    _of: std::marker::PhantomData,
                                                                },
                                                                228,
                                                                <basic_string<i8>>::to_string_view({
                                                                    get_bool_assertion_failure_message(
                                                                        t_2.p(),
                                                                        &raw const gtest_are_.assertion_result,
                                                                        c"SignedSubOverflow32(i, j, &val)".as_ptr(),
                                                                        c"true".as_ptr(),
                                                                        c"false".as_ptr(),
                                                                    );
                                                                    t_2.live()
                                                                }),
                                                            );
                                                            AssertHelper::assign(t_3.live(), a);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare::<i32, i32>(
                                                        &raw mut gtest_ar,
                                                        c"i - j".as_ptr(),
                                                        c"val".as_ptr(),
                                                        &i.wrapping_sub(j),
                                                        &raw const val,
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                229,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_SIGNED_SUB_OVERFLOW32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_signed_sub_overflow32_test_test_info() {
    *BITS_SIGNED_SUB_OVERFLOW32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsSignedSubOverflow32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SignedSubOverflow32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    216,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                216,
            ),
            UniquePtrBitsSignedSubOverflow32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsSignedSubOverflow32Test>>(
                    TestFactoryImplVtable::<BitsSignedSubOverflow32Test>::new_bits_signed_sub_overflow32_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsSignedSubOverflow32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_SIGNED_SUB_OVERFLOW32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsSignedSubOverflow32TestVtable {
            destroy: BitsSignedSubOverflow32Test::destroy,
            delete: |p0| unsafe {
                BitsSignedSubOverflow32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsSignedSubOverflow32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsSignedMulHigh32Test {
    pub base: Test,
}

impl BitsSignedMulHigh32Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SignedMulHigh32(0, 0)".as_ptr(),
                &0,
                &signed_mul_high32(0, 0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut i_i: i32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                237,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<2>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"i\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    i,
                                ),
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
                                        {
                                            rt::local!(gtest_trace_2, ScopedTrace);
                                            {
                                                rt::temp!(t, Message);
                                                ScopedTrace::construct_message(
                                                    gtest_trace_2,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    238,
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<4>(
                                                            Message::shl_i8_array::<2>(
                                                                {
                                                                    Message::construct(t.p());
                                                                    t.live()
                                                                },
                                                                rt::literal(b"j\0"),
                                                            ),
                                                            rt::literal(b" = \0"),
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                            while !j_done {
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare::<i32, i32>(
                                                        &raw mut gtest_ar,
                                                        c"0".as_ptr(),
                                                        c"SignedMulHigh32(i, j)".as_ptr(),
                                                        &0,
                                                        &signed_mul_high32(i, j),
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                238,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-1073741824".as_ptr(),
                c"SignedMulHigh32(std::numeric_limits<int32_t>::max(), std::numeric_limits<int32_t>::min())".as_ptr(),
                &-1073741824,
                &signed_mul_high32(i32::MAX, i32::MIN),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-1073741824".as_ptr(),
                c"SignedMulHigh32(std::numeric_limits<int32_t>::min(), std::numeric_limits<int32_t>::max())".as_ptr(),
                &-1073741824,
                &signed_mul_high32(i32::MIN, i32::MAX),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SignedMulHigh32(1024 * 1024 * 1024, 4)".as_ptr(),
                &1,
                &signed_mul_high32(1024 * 1024 * 1024, 4),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"SignedMulHigh32(8 * 1024, 1024 * 1024)".as_ptr(),
                &2,
                &signed_mul_high32(8 * 1024, 1024 * 1024),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BITS_SIGNED_MUL_HIGH32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_signed_mul_high32_test_test_info() {
    *BITS_SIGNED_MUL_HIGH32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsSignedMulHigh32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SignedMulHigh32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    235,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                235,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                235,
            ),
            UniquePtrBitsSignedMulHigh32Test::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<BitsSignedMulHigh32Test>>(TestFactoryImplVtable::<
                        BitsSignedMulHigh32Test,
                    >::new_bits_signed_mul_high32_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsSignedMulHigh32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_SIGNED_MUL_HIGH32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsSignedMulHigh32TestVtable {
            destroy: BitsSignedMulHigh32Test::destroy,
            delete: |p0| unsafe {
                BitsSignedMulHigh32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsSignedMulHigh32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsSignedMulHighAndAdd32Test {
    pub base: Test,
}

impl BitsSignedMulHighAndAdd32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i_i: i32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                250,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<2>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"i\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !i_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"i".as_ptr(),
                                    c"SignedMulHighAndAdd32(0, 0, i)".as_ptr(),
                                    &raw const i,
                                    &signed_mul_high_and_add32(0, 0, i),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            251,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            let mut j_i: i32 = 1;
                            while j_i <= i {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_2, ScopedTrace);
                                            {
                                                rt::temp!(t, Message);
                                                ScopedTrace::construct_message(
                                                    gtest_trace_2,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    252,
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<4>(
                                                            Message::shl_i8_array::<2>(
                                                                {
                                                                    Message::construct(t.p());
                                                                    t.live()
                                                                },
                                                                rt::literal(b"j\0"),
                                                            ),
                                                            rt::literal(b" = \0"),
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                            while !j_done {
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare::<i32, i32>(
                                                        &raw mut gtest_ar,
                                                        c"i".as_ptr(),
                                                        c"SignedMulHighAndAdd32(j, j, i)".as_ptr(),
                                                        &raw const i,
                                                        &signed_mul_high_and_add32(j, j, i),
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                253,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"i + 1".as_ptr(),
                                    c"SignedMulHighAndAdd32(1024 * 1024 * 1024, 4, i)".as_ptr(),
                                    &i.wrapping_add(1),
                                    &signed_mul_high_and_add32(1024 * 1024 * 1024, 4, i),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            255,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_SIGNED_MUL_HIGH_AND_ADD32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_signed_mul_high_and_add32_test_test_info() {
    *BITS_SIGNED_MUL_HIGH_AND_ADD32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsSignedMulHighAndAdd32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SignedMulHighAndAdd32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    249,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                249,
            ),
            UniquePtrBitsSignedMulHighAndAdd32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsSignedMulHighAndAdd32Test>>(
                    TestFactoryImplVtable::<BitsSignedMulHighAndAdd32Test>::new_bits_signed_mul_high_and_add32_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsSignedMulHighAndAdd32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_SIGNED_MUL_HIGH_AND_ADD32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsSignedMulHighAndAdd32TestVtable {
            destroy: BitsSignedMulHighAndAdd32Test::destroy,
            delete: |p0| unsafe {
                BitsSignedMulHighAndAdd32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsSignedMulHighAndAdd32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsSignedDiv32Test {
    pub base: Test,
}

impl BitsSignedDiv32Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::min()".as_ptr(),
                c"SignedDiv32(std::numeric_limits<int32_t>::min(), -1)".as_ptr(),
                &i32::MIN,
                &signed_div32(i32::MIN, -1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::max()".as_ptr(),
                c"SignedDiv32(std::numeric_limits<int32_t>::max(), 1)".as_ptr(),
                &i32::MAX,
                &signed_div32(i32::MAX, 1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        264,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut i_i: i32 = 0;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                265,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<2>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"i\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !i_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"0".as_ptr(),
                                    c"SignedDiv32(i, 0)".as_ptr(),
                                    &0,
                                    &signed_div32(i, 0),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            266,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            let mut j_i: i32 = 1;
                            while j_i <= i {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_2, ScopedTrace);
                                            {
                                                rt::temp!(t, Message);
                                                ScopedTrace::construct_message(
                                                    gtest_trace_2,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    267,
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<4>(
                                                            Message::shl_i8_array::<2>(
                                                                {
                                                                    Message::construct(t.p());
                                                                    t.live()
                                                                },
                                                                rt::literal(b"j\0"),
                                                            ),
                                                            rt::literal(b" = \0"),
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                            while !j_done {
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare::<i32, i32>(
                                                        &raw mut gtest_ar,
                                                        c"1".as_ptr(),
                                                        c"SignedDiv32(j, j)".as_ptr(),
                                                        &1,
                                                        &signed_div32(j, j),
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                268,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare::<i32, i32>(
                                                        &raw mut gtest_ar,
                                                        c"i / j".as_ptr(),
                                                        c"SignedDiv32(i, j)".as_ptr(),
                                                        &rt::div(i, j),
                                                        &signed_div32(i, j),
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                269,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare::<i32, i32>(
                                                        &raw mut gtest_ar,
                                                        c"-i / j".as_ptr(),
                                                        c"SignedDiv32(i, -j)".as_ptr(),
                                                        &rt::div(i.wrapping_neg(), j),
                                                        &signed_div32(i, j.wrapping_neg()),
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                270,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_SIGNED_DIV32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_signed_div32_test_test_info() {
    *BITS_SIGNED_DIV32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsSignedDiv32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SignedDiv32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    260,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                260,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                260,
            ),
            UniquePtrBitsSignedDiv32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsSignedDiv32Test>>(TestFactoryImplVtable::<
                    BitsSignedDiv32Test,
                >::new_bits_signed_div32_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsSignedDiv32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_SIGNED_DIV32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsSignedDiv32TestVtable {
            destroy: BitsSignedDiv32Test::destroy,
            delete: |p0| unsafe {
                BitsSignedDiv32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsSignedDiv32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsSignedMod32Test {
    pub base: Test,
}

impl BitsSignedMod32Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SignedMod32(std::numeric_limits<int32_t>::min(), -1)".as_ptr(),
                &0,
                &signed_mod32(i32::MIN, -1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        277,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SignedMod32(std::numeric_limits<int32_t>::max(), 1)".as_ptr(),
                &0,
                &signed_mod32(i32::MAX, 1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut i_i: i32 = 0;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                279,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<2>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"i\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !i_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"0".as_ptr(),
                                    c"SignedMod32(i, 0)".as_ptr(),
                                    &0,
                                    &signed_mod32(i, 0),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            280,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            let mut j_i: i32 = 1;
                            while j_i <= i {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_2, ScopedTrace);
                                            {
                                                rt::temp!(t, Message);
                                                ScopedTrace::construct_message(
                                                    gtest_trace_2,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    281,
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<4>(
                                                            Message::shl_i8_array::<2>(
                                                                {
                                                                    Message::construct(t.p());
                                                                    t.live()
                                                                },
                                                                rt::literal(b"j\0"),
                                                            ),
                                                            rt::literal(b" = \0"),
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                            while !j_done {
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare::<i32, i32>(
                                                        &raw mut gtest_ar,
                                                        c"0".as_ptr(),
                                                        c"SignedMod32(j, j)".as_ptr(),
                                                        &0,
                                                        &signed_mod32(j, j),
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                282,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare::<i32, i32>(
                                                        &raw mut gtest_ar,
                                                        c"i % j".as_ptr(),
                                                        c"SignedMod32(i, j)".as_ptr(),
                                                        &rt::rem(i, j),
                                                        &signed_mod32(i, j),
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                283,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare::<i32, i32>(
                                                        &raw mut gtest_ar,
                                                        c"i % j".as_ptr(),
                                                        c"SignedMod32(i, -j)".as_ptr(),
                                                        &rt::rem(i, j),
                                                        &signed_mod32(i, j.wrapping_neg()),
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                284,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_SIGNED_MOD32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_signed_mod32_test_test_info() {
    *BITS_SIGNED_MOD32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsSignedMod32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SignedMod32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    276,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                276,
            ),
            UniquePtrBitsSignedMod32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsSignedMod32Test>>(TestFactoryImplVtable::<
                    BitsSignedMod32Test,
                >::new_bits_signed_mod32_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsSignedMod32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_SIGNED_MOD32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsSignedMod32TestVtable {
            destroy: BitsSignedMod32Test::destroy,
            delete: |p0| unsafe {
                BitsSignedMod32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsSignedMod32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsUnsignedAddOverflow32Test {
    pub base: Test,
}

impl BitsUnsignedAddOverflow32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut val: u32 = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(unsigned_add_overflow32(0, 0, &raw mut val)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        292,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"UnsignedAddOverflow32(0, 0, &val)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"val".as_ptr(), &0, &raw const val);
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        293,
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
                    assertion_result: AssertionResult::from_bool(unsigned_add_overflow32(u32::MAX, 1, &raw mut val)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        295,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"UnsignedAddOverflow32(std::numeric_limits<uint32_t>::max(), 1u, &val)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"std::numeric_limits<uint32_t>::min()".as_ptr(),
                c"val".as_ptr(),
                &u32::MIN,
                &raw const val,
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        296,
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
                    assertion_result: AssertionResult::from_bool(unsigned_add_overflow32(
                        u32::MAX,
                        u32::MAX,
                        &raw mut val
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        299,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"UnsignedAddOverflow32(std::numeric_limits<uint32_t>::max(), std::numeric_limits<uint32_t>::max(), &val)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let mut i_i: u32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                300,
                                Message::shl::<u32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<2>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"i\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    i,
                                ),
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
                                        {
                                            rt::local!(gtest_trace_2, ScopedTrace);
                                            {
                                                rt::temp!(t, Message);
                                                ScopedTrace::construct_message(
                                                    gtest_trace_2,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    301,
                                                    Message::shl::<u32>(
                                                        Message::shl_i8_array::<4>(
                                                            Message::shl_i8_array::<2>(
                                                                {
                                                                    Message::construct(t.p());
                                                                    t.live()
                                                                },
                                                                rt::literal(b"j\0"),
                                                            ),
                                                            rt::literal(b" = \0"),
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                            while !j_done {
                                                {
                                                    rt::scoped!(
                                                        AssertionResultExpectation,
                                                        gtest_are_ = AssertionResultExpectation {
                                                            assertion_result: AssertionResult::from_bool(
                                                                unsigned_add_overflow32(i, j, &raw mut val)
                                                            ),
                                                            expected_result: false
                                                        }
                                                    );
                                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                        {
                                                            rt::temp!(t, Message);
                                                            rt::temp!(t_2, basic_string<i8>);
                                                            rt::temp!(t_3, AssertHelper);
                                                            Message::construct(t.p());
                                                            let a = t.live() as *const Message;
                                                            AssertHelper::construct_string_view(
                                                                t_3.p(),
                                                                TestPartResultType::NonFatalFailure,
                                                                basic_string_view::<i8, CharTraitsI8> {
                                                                    __data:
                                                                        c"../../test/unittests/base/bits-unittest.cc"
                                                                            .as_ptr(),
                                                                    __size: 42,
                                                                    _of: std::marker::PhantomData,
                                                                },
                                                                302,
                                                                <basic_string<i8>>::to_string_view({
                                                                    get_bool_assertion_failure_message(
                                                                        t_2.p(),
                                                                        &raw const gtest_are_.assertion_result,
                                                                        c"UnsignedAddOverflow32(i, j, &val)".as_ptr(),
                                                                        c"true".as_ptr(),
                                                                        c"false".as_ptr(),
                                                                    );
                                                                    t_2.live()
                                                                }),
                                                            );
                                                            AssertHelper::assign(t_3.live(), a);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare_u32(
                                                        &raw mut gtest_ar,
                                                        c"i + j".as_ptr(),
                                                        c"val".as_ptr(),
                                                        &i.wrapping_add(j),
                                                        &raw const val,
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                303,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_UNSIGNED_ADD_OVERFLOW32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_unsigned_add_overflow32_test_test_info() {
    *BITS_UNSIGNED_ADD_OVERFLOW32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsUnsignedAddOverflow32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnsignedAddOverflow32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    290,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                290,
            ),
            UniquePtrBitsUnsignedAddOverflow32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsUnsignedAddOverflow32Test>>(
                    TestFactoryImplVtable::<BitsUnsignedAddOverflow32Test>::new_bits_unsigned_add_overflow32_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsUnsignedAddOverflow32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_UNSIGNED_ADD_OVERFLOW32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsUnsignedAddOverflow32TestVtable {
            destroy: BitsUnsignedAddOverflow32Test::destroy,
            delete: |p0| unsafe {
                BitsUnsignedAddOverflow32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsUnsignedAddOverflow32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsUnsignedDiv32Test {
    pub base: Test,
}

impl BitsUnsignedDiv32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i_i: u32 = 0;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                310,
                                Message::shl::<u32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<2>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"i\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !i_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare_u32(
                                    &raw mut gtest_ar,
                                    c"0u".as_ptr(),
                                    c"UnsignedDiv32(i, 0)".as_ptr(),
                                    &0,
                                    &unsigned_div32(i, 0),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            311,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            let mut j_i = i.wrapping_add(1);
                            while j_i <= 100 {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_2, ScopedTrace);
                                            {
                                                rt::temp!(t, Message);
                                                ScopedTrace::construct_message(
                                                    gtest_trace_2,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    312,
                                                    Message::shl::<u32>(
                                                        Message::shl_i8_array::<4>(
                                                            Message::shl_i8_array::<2>(
                                                                {
                                                                    Message::construct(t.p());
                                                                    t.live()
                                                                },
                                                                rt::literal(b"j\0"),
                                                            ),
                                                            rt::literal(b" = \0"),
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                            while !j_done {
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare_u32(
                                                        &raw mut gtest_ar,
                                                        c"1u".as_ptr(),
                                                        c"UnsignedDiv32(j, j)".as_ptr(),
                                                        &1,
                                                        &unsigned_div32(j, j),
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                313,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare_u32(
                                                        &raw mut gtest_ar,
                                                        c"i / j".as_ptr(),
                                                        c"UnsignedDiv32(i, j)".as_ptr(),
                                                        &rt::div(i, j),
                                                        &unsigned_div32(i, j),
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                314,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i += 1;
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_UNSIGNED_DIV32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_unsigned_div32_test_test_info() {
    *BITS_UNSIGNED_DIV32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsUnsignedDiv32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnsignedDiv32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    309,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                309,
            ),
            UniquePtrBitsUnsignedDiv32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsUnsignedDiv32Test>>(TestFactoryImplVtable::<
                    BitsUnsignedDiv32Test,
                >::new_bits_unsigned_div32_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsUnsignedDiv32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_UNSIGNED_DIV32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsUnsignedDiv32TestVtable {
            destroy: BitsUnsignedDiv32Test::destroy,
            delete: |p0| unsafe {
                BitsUnsignedDiv32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsUnsignedDiv32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsUnsignedMod32Test {
    pub base: Test,
}

impl BitsUnsignedMod32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i_i: u32 = 0;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                321,
                                Message::shl::<u32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<2>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"i\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !i_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare_u32(
                                    &raw mut gtest_ar,
                                    c"0u".as_ptr(),
                                    c"UnsignedMod32(i, 0)".as_ptr(),
                                    &0,
                                    &unsigned_mod32(i, 0),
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
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            322,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            let mut j_i = i.wrapping_add(1);
                            while j_i <= 100 {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_2, ScopedTrace);
                                            {
                                                rt::temp!(t, Message);
                                                ScopedTrace::construct_message(
                                                    gtest_trace_2,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    323,
                                                    Message::shl::<u32>(
                                                        Message::shl_i8_array::<4>(
                                                            Message::shl_i8_array::<2>(
                                                                {
                                                                    Message::construct(t.p());
                                                                    t.live()
                                                                },
                                                                rt::literal(b"j\0"),
                                                            ),
                                                            rt::literal(b" = \0"),
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                            while !j_done {
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare_u32(
                                                        &raw mut gtest_ar,
                                                        c"0u".as_ptr(),
                                                        c"UnsignedMod32(j, j)".as_ptr(),
                                                        &0,
                                                        &unsigned_mod32(j, j),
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                324,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::compare_u32(
                                                        &raw mut gtest_ar,
                                                        c"i % j".as_ptr(),
                                                        c"UnsignedMod32(i, j)".as_ptr(),
                                                        &rt::rem(i, j),
                                                        &unsigned_mod32(i, j),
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
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                325,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i += 1;
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i += 1;
        }
    }
}

pub static BITS_UNSIGNED_MOD32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bits_unsigned_mod32_test_test_info() {
    *BITS_UNSIGNED_MOD32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitsUnsignedMod32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnsignedMod32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    320,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                320,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                320,
            ),
            UniquePtrBitsUnsignedMod32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitsUnsignedMod32Test>>(TestFactoryImplVtable::<
                    BitsUnsignedMod32Test,
                >::new_bits_unsigned_mod32_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitsUnsignedMod32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BITS_UNSIGNED_MOD32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: BitsUnsignedMod32TestVtable {
            destroy: BitsUnsignedMod32Test::destroy,
            delete: |p0| unsafe {
                BitsUnsignedMod32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitsUnsignedMod32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
