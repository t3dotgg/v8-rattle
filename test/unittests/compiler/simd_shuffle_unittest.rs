// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/simd-shuffle-unittest.cc

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_016d_f016d, __Cr_unique_ptr_29db_529db, __Cr_unique_ptr_441e_d441e,
    __Cr_unique_ptr_d18d_553d6404547bd18d, __Cr_unique_ptr_dad1_1dad1, __Cr_unique_ptr_e65c_8e65c, make_unique_T_712,
    unique_ptr_194f, unique_ptr_1d7a, unique_ptr_2499, unique_ptr_2ff8, unique_ptr_3a9f, unique_ptr_3d9d,
    unique_ptr_431b, unique_ptr_46fb, unique_ptr_67f0, unique_ptr_6822, unique_ptr_78e6, unique_ptr_80ca,
    unique_ptr_8416, unique_ptr_909d, unique_ptr_91ae, unique_ptr_9baf, unique_ptr_a7d2, unique_ptr_af5f,
    unique_ptr_bd9a, unique_ptr_be9f, unique_ptr_c131, unique_ptr_db66, unique_ptr_e6af,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair_CanonicalShuffle_d4ca, pair_CanonicalShuffle_d4f0,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_i32_i32_i32_i32;
use crate::src::compiler::backend::simd_shuffle::{
    SimdShuffle, SimdShuffle_CanonicalShuffle, simd_shuffle_canonical_shuffle,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::ElementsAre_i32_i32_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_SimdShuffleTest;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreMatcher, PredicateFormatterFromMatcher, internal_MakePredicateFormatterFromMatcher_T_1737_827cb,
};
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

/// Helper to make calls to private shuffle functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest),
    pub delete: unsafe fn(*mut SimdShuffleTest),
    pub SetUp: unsafe fn(*mut SimdShuffleTest),
    pub TearDown: unsafe fn(*mut SimdShuffleTest),
    pub TestBody: unsafe fn(*mut SimdShuffleTest),
    pub Setup: unsafe fn(*mut SimdShuffleTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_VTABLE: rt::Const<(rt::VTable<SimdShuffleTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_vtable {
        destroy: SimdShuffleTest::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SimdShuffleTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TestShuffle<const Size: i32, const N: usize = 16> {
    pub non_canonical: __Cr_array_b7f31<u8, N>,
    pub canonical: __Cr_array_b7f31<u8, N>,
    pub needs_swap: bool,
    pub is_swizzle: bool,
}

impl SimdShuffleTest {
    /// Call testing members in wasm.
    #[inline]
    pub unsafe fn CanonicalizeShuffle(
        inputs_equal: bool,
        shuffle: *mut __Cr_array_b7f31<u8, 16>,
        needs_swap: *mut bool,
        is_swizzle: *mut bool,
    ) {
        SimdShuffle::CanonicalizeShuffle::<16>(
            inputs_equal,
            __Cr_array_b7f31::<u8, 16>::op_index(shuffle, 0),
            needs_swap,
            is_swizzle,
        );
    }

    #[inline]
    pub unsafe fn CanonicalizeHalfShuffle(
        inputs_equal: bool,
        shuffle: *mut __Cr_array_b7f31<u8, 8>,
        needs_swap: *mut bool,
        is_swizzle: *mut bool,
    ) {
        SimdShuffle::CanonicalizeShuffle::<8>(
            inputs_equal,
            __Cr_array_b7f31::<u8, 8>::op_index(shuffle, 0),
            needs_swap,
            is_swizzle,
        );
    }

    #[inline]
    pub unsafe fn TryMatchIdentity(shuffle: *const __Cr_array_b7f31<u8, 16>) -> bool {
        SimdShuffle::TryMatchIdentity(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0))
    }

    #[inline]
    pub unsafe fn TryMatchSplat_16(shuffle: *const __Cr_array_b7f31<u8, 16>, index: *mut i32) -> bool {
        SimdShuffle::TryMatchSplat_16_16_16(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0), index)
    }

    #[inline]
    pub unsafe fn TryMatchSplat<const LANES: i32, const N: usize>(
        shuffle: *const __Cr_array_b7f31<u8, 16>,
        index: *mut i32,
    ) -> bool {
        SimdShuffle::TryMatchSplat::<LANES, N>(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0), index)
    }

    #[inline]
    pub unsafe fn TryMatch64x1Shuffle(shuffle: *const __Cr_array_b7f31<u8, 16>, shuffle64x1: *mut u8) -> bool {
        SimdShuffle::TryMatch64x1Shuffle(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0), shuffle64x1)
    }

    #[inline]
    pub unsafe fn TryMatch64x2Shuffle(shuffle: *const __Cr_array_b7f31<u8, 16>, shuffle64x2: *mut u8) -> bool {
        SimdShuffle::TryMatch64x2Shuffle(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0), shuffle64x2)
    }

    #[inline]
    pub unsafe fn TryMatch32x1Shuffle(shuffle: *const __Cr_array_b7f31<u8, 16>, shuffle32x1: *mut u8) -> bool {
        SimdShuffle::TryMatch32x1Shuffle(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0), shuffle32x1)
    }

    #[inline]
    pub unsafe fn TryMatch32x2Shuffle(shuffle: *const __Cr_array_b7f31<u8, 16>, shuffle32x2: *mut u8) -> bool {
        SimdShuffle::TryMatch32x2Shuffle(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0), shuffle32x2)
    }

    #[inline]
    pub unsafe fn TryMatch32x4Shuffle(shuffle: *const __Cr_array_b7f31<u8, 16>, shuffle32x4: *mut u8) -> bool {
        SimdShuffle::TryMatch32x4Shuffle(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0), shuffle32x4)
    }

    #[inline]
    pub unsafe fn TryMatch32x8Shuffle(shuffle: *const __Cr_array_b7f31<u8, 32>, shuffle32x8: *mut u8) -> bool {
        SimdShuffle::TryMatch32x8Shuffle(__Cr_array_b7f31::<u8, 32>::op_index_const(shuffle, 0), shuffle32x8)
    }

    #[inline]
    pub unsafe fn TryMatch32x4Reverse(shuffle32x4: *const u8) -> bool { SimdShuffle::TryMatch32x4Reverse(shuffle32x4) }

    #[inline]
    pub unsafe fn TryMatch32x4OneLaneSwizzle(shuffle32x4: *const u8, from: *mut u8, to: *mut u8) -> bool {
        SimdShuffle::TryMatch32x4OneLaneSwizzle(shuffle32x4, from, to)
    }

    #[inline]
    pub unsafe fn TryMatch16x1Shuffle(shuffle: *const __Cr_array_b7f31<u8, 16>, shuffle16x1: *mut u8) -> bool {
        SimdShuffle::TryMatch16x1Shuffle(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0), shuffle16x1)
    }

    #[inline]
    pub unsafe fn TryMatch16x2Shuffle(shuffle: *const __Cr_array_b7f31<u8, 16>, shuffle16x2: *mut u8) -> bool {
        SimdShuffle::TryMatch16x2Shuffle(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0), shuffle16x2)
    }

    #[inline]
    pub unsafe fn TryMatch16x4Shuffle(shuffle: *const __Cr_array_b7f31<u8, 16>, shuffle16x4: *mut u8) -> bool {
        SimdShuffle::TryMatch16x4Shuffle(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0), shuffle16x4)
    }

    #[inline]
    pub unsafe fn TryMatch16x8Shuffle(shuffle: *const __Cr_array_b7f31<u8, 16>, shuffle16x8: *mut u8) -> bool {
        SimdShuffle::TryMatch16x8Shuffle(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0), shuffle16x8)
    }

    #[inline]
    pub unsafe fn TryMatchConcat(shuffle: *const __Cr_array_b7f31<u8, 16>, offset: *mut u8) -> bool {
        SimdShuffle::TryMatchConcat(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0), offset)
    }

    #[inline]
    pub unsafe fn TryMatchBlend(shuffle: *const __Cr_array_b7f31<u8, 16>) -> bool {
        SimdShuffle::TryMatchBlend(__Cr_array_b7f31::<u8, 16>::op_index_const(shuffle, 0))
    }

    #[inline]
    pub unsafe fn TryMatchVpshufd(shuffle32x8: *const u8, control: *mut u8) -> bool {
        SimdShuffle::TryMatchVpshufd(shuffle32x8, control)
    }

    #[inline]
    pub unsafe fn TryMatchShufps256(shuffle32x8: *const u8, control: *mut u8) -> bool {
        SimdShuffle::TryMatchShufps256(shuffle32x8, control)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_CanonicalizeShuffle_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_CanonicalizeShuffle_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_CanonicalizeShuffle_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_CanonicalizeShuffle_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_CanonicalizeShuffle_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_CanonicalizeShuffle_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_CanonicalizeShuffle_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_CanonicalizeShuffle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_CanonicalizeShuffle_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_CanonicalizeShuffle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_CanonicalizeShuffle_Test_vtable {
        destroy: SimdShuffleTest_CanonicalizeShuffle_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_CanonicalizeShuffle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_CanonicalizeShuffle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_CanonicalizeShuffle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_CanonicalizeShuffle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kInputsEqual = true;
        let kNeedsSwap = true;
        let kIsSwizzle = true;
        let mut needs_swap = false;
        let mut is_swizzle = false;
        // Test canonicalization driven by input shuffle.
        // Identity is canonical.
        // Non-canonical identity requires a swap.
        // General shuffle, canonical is unchanged.
        // Non-canonical shuffle requires a swap.
        let mut test_shuffles: [SimdShuffleTest_TestShuffle<16>; 4] = [
            SimdShuffleTest_TestShuffle::<16, 16> {
                non_canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
                },
                canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
                },
                needs_swap: !kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<16, 16> {
                non_canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31],
                },
                canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
                },
                needs_swap: kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<16, 16> {
                non_canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23],
                },
                canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23],
                },
                needs_swap: !kNeedsSwap,
                is_swizzle: !kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<16, 16> {
                non_canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [16, 0, 17, 1, 18, 2, 19, 3, 20, 4, 21, 5, 22, 6, 23, 7],
                },
                canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23],
                },
                needs_swap: kNeedsSwap,
                is_swizzle: !kIsSwizzle,
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const test_shuffles) {
            let mut shuffle = (*(&raw mut test_shuffles as *mut SimdShuffleTest_TestShuffle<16>).add(i)).non_canonical;
            SimdShuffleTest::CanonicalizeShuffle(
                !kInputsEqual,
                &raw mut shuffle,
                &raw mut needs_swap,
                &raw mut is_swizzle,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_ed5bb::<16>(
                    &raw mut gtest_ar,
                    c"shuffle".as_ptr(),
                    c"test_shuffles[i].canonical".as_ptr(),
                    &raw const shuffle,
                    &raw const (*(&raw mut test_shuffles as *mut SimdShuffleTest_TestShuffle<16>).add(i)).canonical,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            162,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"needs_swap".as_ptr(),
                    c"test_shuffles[i].needs_swap".as_ptr(),
                    &raw const needs_swap,
                    &raw const (*(&raw mut test_shuffles as *mut SimdShuffleTest_TestShuffle<16>).add(i)).needs_swap,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            163,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"is_swizzle".as_ptr(),
                    c"test_shuffles[i].is_swizzle".as_ptr(),
                    &raw const is_swizzle,
                    &raw const (*(&raw mut test_shuffles as *mut SimdShuffleTest_TestShuffle<16>).add(i)).is_swizzle,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            164,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        // Test canonicalization when inputs are equal (explicit swizzle).
        // Identity is canonical.
        // Non-canonical identity requires a swap.
        // Canonicalized to swizzle.
        // Canonicalized to swizzle.
        let mut test_swizzles: [SimdShuffleTest_TestShuffle<16>; 4] = [
            SimdShuffleTest_TestShuffle::<16, 16> {
                non_canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
                },
                canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
                },
                needs_swap: !kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<16, 16> {
                non_canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31],
                },
                canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
                },
                needs_swap: !kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<16, 16> {
                non_canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23],
                },
                canonical: __Cr_array_b7f31::<u8, 16> { __elems_: [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7] },
                needs_swap: !kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<16, 16> {
                non_canonical: __Cr_array_b7f31::<u8, 16> {
                    __elems_: [16, 0, 17, 1, 18, 2, 19, 3, 20, 4, 21, 5, 22, 6, 23, 7],
                },
                canonical: __Cr_array_b7f31::<u8, 16> { __elems_: [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7] },
                needs_swap: !kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const test_swizzles) {
            let mut shuffle = (*(&raw mut test_swizzles as *mut SimdShuffleTest_TestShuffle<16>).add(i)).non_canonical;
            SimdShuffleTest::CanonicalizeShuffle(
                kInputsEqual,
                &raw mut shuffle,
                &raw mut needs_swap,
                &raw mut is_swizzle,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_ed5bb::<16>(
                    &raw mut gtest_ar,
                    c"shuffle".as_ptr(),
                    c"test_swizzles[i].canonical".as_ptr(),
                    &raw const shuffle,
                    &raw const (*(&raw mut test_swizzles as *mut SimdShuffleTest_TestShuffle<16>).add(i)).canonical,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            193,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"needs_swap".as_ptr(),
                    c"test_swizzles[i].needs_swap".as_ptr(),
                    &raw const needs_swap,
                    &raw const (*(&raw mut test_swizzles as *mut SimdShuffleTest_TestShuffle<16>).add(i)).needs_swap,
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            194,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"is_swizzle".as_ptr(),
                    c"test_swizzles[i].is_swizzle".as_ptr(),
                    &raw const is_swizzle,
                    &raw const (*(&raw mut test_swizzles as *mut SimdShuffleTest_TestShuffle<16>).add(i)).is_swizzle,
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            195,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static SimdShuffleTest_CanonicalizeShuffle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_CanonicalizeShuffle_Test_test_info_() {
    *SimdShuffleTest_CanonicalizeShuffle_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_909d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CanonicalizeShuffle".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        128,
                    );
                    t_2.live()
                },
                GetTypeId_SimdShuffleTest(),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    128,
                ),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    128,
                ),
                unique_ptr_909d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_CanonicalizeShuffle_Test>>(
                        TestFactoryImpl::<SimdShuffleTest_CanonicalizeShuffle_Test>::internal_new_e8adf(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SimdShuffleTest_CanonicalizeShuffle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_CanonicalizeHalfShuffle_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_CanonicalizeHalfShuffle_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_CanonicalizeHalfShuffle_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_CanonicalizeHalfShuffle_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_CanonicalizeHalfShuffle_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_CanonicalizeHalfShuffle_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_CanonicalizeHalfShuffle_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_CanonicalizeHalfShuffle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_CanonicalizeHalfShuffle_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_CanonicalizeHalfShuffle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_CanonicalizeHalfShuffle_Test_vtable {
        destroy: SimdShuffleTest_CanonicalizeHalfShuffle_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_CanonicalizeHalfShuffle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_CanonicalizeHalfShuffle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_CanonicalizeHalfShuffle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_CanonicalizeHalfShuffle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kInputsEqual = true;
        let kNeedsSwap = true;
        let kIsSwizzle = true;
        let mut needs_swap = false;
        let mut is_swizzle = false;
        // Test canonicalization driven by input shuffle.
        // Identity is canonical.
        // Non-canonical identity requires a swap.
        // General shuffle, canonical is unchanged.
        // Non-canonical shuffle requires a swap.
        let mut test_shuffles: [SimdShuffleTest_TestShuffle<8, 8>; 4] = [
            SimdShuffleTest_TestShuffle::<8, 8> {
                non_canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7] },
                canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7] },
                needs_swap: !kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<8, 8> {
                non_canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [16, 17, 18, 19, 20, 21, 22, 23] },
                canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7] },
                needs_swap: kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<8, 8> {
                non_canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 16, 1, 17, 2, 18, 3, 19] },
                canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 16, 1, 17, 2, 18, 3, 19] },
                needs_swap: !kNeedsSwap,
                is_swizzle: !kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<8, 8> {
                non_canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [16, 0, 17, 1, 18, 2, 19, 3] },
                canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 16, 1, 17, 2, 18, 3, 19] },
                needs_swap: kNeedsSwap,
                is_swizzle: !kIsSwizzle,
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const test_shuffles) {
            let mut shuffle =
                (*(&raw mut test_shuffles as *mut SimdShuffleTest_TestShuffle<8, 8>).add(i)).non_canonical;
            SimdShuffleTest::CanonicalizeHalfShuffle(
                !kInputsEqual,
                &raw mut shuffle,
                &raw mut needs_swap,
                &raw mut is_swizzle,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_ed5bb::<8>(
                    &raw mut gtest_ar,
                    c"shuffle".as_ptr(),
                    c"test_shuffles[i].canonical".as_ptr(),
                    &raw const shuffle,
                    &raw const (*(&raw mut test_shuffles as *mut SimdShuffleTest_TestShuffle<8, 8>).add(i)).canonical,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            233,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"needs_swap".as_ptr(),
                    c"test_shuffles[i].needs_swap".as_ptr(),
                    &raw const needs_swap,
                    &raw const (*(&raw mut test_shuffles as *mut SimdShuffleTest_TestShuffle<8, 8>).add(i)).needs_swap,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            234,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"is_swizzle".as_ptr(),
                    c"test_shuffles[i].is_swizzle".as_ptr(),
                    &raw const is_swizzle,
                    &raw const (*(&raw mut test_shuffles as *mut SimdShuffleTest_TestShuffle<8, 8>).add(i)).is_swizzle,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            235,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        // Test canonicalization when inputs are equal (explicit swizzle).
        // Identity is canonical.
        // Second-lane identity masks down to [0..7].
        // Interleaved 8x8 swizzle.
        // Interleaved 8x8 swizzle, starting from src1.
        // Interleaved 8x8 swizzle, starting from upper half of src0.
        // Interleaved 8x8 swizzle, starting from upper half of src1.
        let mut test_swizzles: [SimdShuffleTest_TestShuffle<8, 8>; 6] = [
            SimdShuffleTest_TestShuffle::<8, 8> {
                non_canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7] },
                canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7] },
                needs_swap: !kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<8, 8> {
                non_canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [16, 17, 18, 19, 20, 21, 22, 23] },
                canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7] },
                needs_swap: !kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<8, 8> {
                non_canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 16, 1, 17, 2, 18, 3, 19] },
                canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 0, 1, 1, 2, 2, 3, 3] },
                needs_swap: !kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<8, 8> {
                non_canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [16, 0, 17, 1, 18, 2, 19, 3] },
                canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 0, 1, 1, 2, 2, 3, 3] },
                needs_swap: !kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<8, 8> {
                non_canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [4, 20, 5, 21, 6, 22, 7, 23] },
                canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [4, 4, 5, 5, 6, 6, 7, 7] },
                needs_swap: !kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
            SimdShuffleTest_TestShuffle::<8, 8> {
                non_canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [20, 4, 21, 5, 22, 6, 23, 7] },
                canonical: __Cr_array_b7f31::<u8, 8> { __elems_: [4, 4, 5, 5, 6, 6, 7, 7] },
                needs_swap: !kNeedsSwap,
                is_swizzle: kIsSwizzle,
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const test_swizzles) {
            let mut shuffle =
                (*(&raw mut test_swizzles as *mut SimdShuffleTest_TestShuffle<8, 8>).add(i)).non_canonical;
            SimdShuffleTest::CanonicalizeHalfShuffle(
                kInputsEqual,
                &raw mut shuffle,
                &raw mut needs_swap,
                &raw mut is_swizzle,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_ed5bb::<8>(
                    &raw mut gtest_ar,
                    c"shuffle".as_ptr(),
                    c"test_swizzles[i].canonical".as_ptr(),
                    &raw const shuffle,
                    &raw const (*(&raw mut test_swizzles as *mut SimdShuffleTest_TestShuffle<8, 8>).add(i)).canonical,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            274,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"needs_swap".as_ptr(),
                    c"test_swizzles[i].needs_swap".as_ptr(),
                    &raw const needs_swap,
                    &raw const (*(&raw mut test_swizzles as *mut SimdShuffleTest_TestShuffle<8, 8>).add(i)).needs_swap,
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            275,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"is_swizzle".as_ptr(),
                    c"test_swizzles[i].is_swizzle".as_ptr(),
                    &raw const is_swizzle,
                    &raw const (*(&raw mut test_swizzles as *mut SimdShuffleTest_TestShuffle<8, 8>).add(i)).is_swizzle,
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            276,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static SimdShuffleTest_CanonicalizeHalfShuffle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_CanonicalizeHalfShuffle_Test_test_info_() {
    *SimdShuffleTest_CanonicalizeHalfShuffle_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_46fb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CanonicalizeHalfShuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            GetTypeId_SimdShuffleTest(),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                199,
            ),
            unique_ptr_46fb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_CanonicalizeHalfShuffle_Test>>(
                    TestFactoryImpl::<SimdShuffleTest_CanonicalizeHalfShuffle_Test>::internal_new_638cc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTest_CanonicalizeHalfShuffle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatchIdentity_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatchIdentity_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatchIdentity_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatchIdentity_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatchIdentity_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatchIdentity_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatchIdentity_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatchIdentity_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatchIdentity_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatchIdentity_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatchIdentity_Test_vtable {
        destroy: SimdShuffleTest_TryMatchIdentity_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatchIdentity_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatchIdentity_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatchIdentity_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SimdShuffleTest_TryMatchIdentity_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Match shuffle that returns first source operand.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchIdentity(&__Cr_array_b7f31::<
                    u8,
                    16,
                > {
                    __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
                })),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        283,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchIdentity( {{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15}})".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // The non-canonicalized identity shuffle doesn't match.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchIdentity(&__Cr_array_b7f31::<
                    u8,
                    16,
                > {
                    __elems_: [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31],
                })),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        286,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_8.p(), &raw const gtest_are_.assertion_result, c"TryMatchIdentity( {{16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31}})".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // Even one lane out of place is not an identity shuffle.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchIdentity(&__Cr_array_b7f31::<
                    u8,
                    16,
                > {
                    __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 31],
                })),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        289,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchIdentity( {{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 31}})".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatchIdentity_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatchIdentity_Test_test_info_() {
    *SimdShuffleTest_TryMatchIdentity_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_db66);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryMatchIdentity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    280,
                );
                t_2.live()
            },
            GetTypeId_SimdShuffleTest(),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                280,
            ),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                280,
            ),
            unique_ptr_db66::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatchIdentity_Test>>(TestFactoryImpl::<
                        SimdShuffleTest_TryMatchIdentity_Test,
                    >::internal_new_da5c2(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTest_TryMatchIdentity_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatchSplat_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatchSplat_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatchSplat_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatchSplat_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatchSplat_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatchSplat_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatchSplat_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatchSplat_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatchSplat_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatchSplat_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatchSplat_Test_vtable {
        destroy: SimdShuffleTest_TryMatchSplat_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatchSplat_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatchSplat_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatchSplat_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SimdShuffleTest_TryMatchSplat_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut index: i32 = 0;
        // All lanes from the same 32 bit source lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchSplat::<4, 4>(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7] },
                    &raw mut index,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        296,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchSplat<4>( {{4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7}}, &index)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"1".as_ptr(), c"index".as_ptr(), &1, &raw const index);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        297,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // It shouldn't match for other vector shapes.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchSplat::<8, 2>(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7] },
                    &raw mut index,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        300,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchSplat<8>( {{4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7}}, &index)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchSplat_16(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7] },
                    &raw mut index,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        302,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchSplat<16>( {{4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7}}, &index)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        // All lanes from the same 16 bit source lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchSplat::<8, 2>(
                    &__Cr_array_b7f31::<u8, 16> {
                        __elems_: [16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17],
                    },
                    &raw mut index,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        306,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_19.p(), &raw const gtest_are_.assertion_result, c"TryMatchSplat<8>( {{16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17}}, &index)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"8".as_ptr(), c"index".as_ptr(), &8, &raw const index);
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        // It shouldn't match for other vector shapes.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchSplat::<4, 4>(
                    &__Cr_array_b7f31::<u8, 16> {
                        __elems_: [16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17],
                    },
                    &raw mut index,
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, basic_string<i8>);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        311,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_26.p(), &raw const gtest_are_.assertion_result, c"TryMatchSplat<4>( {{16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17}}, &index)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchSplat_16(
                    &__Cr_array_b7f31::<u8, 16> {
                        __elems_: [16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17],
                    },
                    &raw mut index,
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_30, basic_string<i8>);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        314,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_30.p(), &raw const gtest_are_.assertion_result, c"TryMatchSplat<16>( {{16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17}}, &index)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_30.live()
                        }),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        // All lanes from the same 8 bit source lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchSplat_16(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7] },
                    &raw mut index,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_34, basic_string<i8>);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        317,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_34.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchSplat<16>( {{7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7}}, &index)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_34.live()
                        }),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"7".as_ptr(), c"index".as_ptr(), &7, &raw const index);
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        // It shouldn't match for other vector shapes.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchSplat::<4, 4>(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7] },
                    &raw mut index,
                )),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        321,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchSplat<4>( {{7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7}}, &index)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchSplat::<8, 2>(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7] },
                    &raw mut index,
                )),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, basic_string<i8>);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        323,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchSplat<8>( {{7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7}}, &index)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatchSplat_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatchSplat_Test_test_info_() {
    *SimdShuffleTest_TryMatchSplat_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_dad1_1dad1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryMatchSplat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    292,
                );
                t_2.live()
            },
            GetTypeId_SimdShuffleTest(),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                292,
            ),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                292,
            ),
            __Cr_unique_ptr_dad1_1dad1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatchSplat_Test>>(TestFactoryImpl::<
                    SimdShuffleTest_TryMatchSplat_Test,
                >::internal_new_4acc8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTest_TryMatchSplat_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatchConcat_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatchConcat_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatchConcat_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatchConcat_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatchConcat_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatchConcat_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatchConcat_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatchConcat_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatchConcat_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatchConcat_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatchConcat_Test_vtable {
        destroy: SimdShuffleTest_TryMatchConcat_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatchConcat_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatchConcat_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatchConcat_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SimdShuffleTest_TryMatchConcat_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut offset: u8 = 0;
        // Ascending indices, jump at end to same input (concatenating swizzle).
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchConcat(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2] },
                    &raw mut offset,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchConcat( {{3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2}}, &offset)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(&raw mut gtest_ar, c"3".as_ptr(), c"offset".as_ptr(), &3, &raw const offset);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        331,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // Ascending indices, jump at end to other input (concatenating shuffle).
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchConcat(
                    &__Cr_array_b7f31::<u8, 16> {
                        __elems_: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19],
                    },
                    &raw mut offset,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        334,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"TryMatchConcat( {{4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19}}, &offset)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(&raw mut gtest_ar, c"4".as_ptr(), c"offset".as_ptr(), &4, &raw const offset);
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        // Shuffles that should not match:
        // Ascending indices, but jump isn't at end/beginning.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchConcat(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [3, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6] },
                    &raw mut offset,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        340,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchConcat( {{3, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6}}, &offset)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        // Ascending indices, but multiple jumps.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchConcat(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3] },
                    &raw mut offset,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, basic_string<i8>);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        343,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchConcat( {{0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3}}, &offset)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatchConcat_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatchConcat_Test_test_info_() {
    *SimdShuffleTest_TryMatchConcat_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d7a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryMatchConcat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    326,
                );
                t_2.live()
            },
            GetTypeId_SimdShuffleTest(),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                326,
            ),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                326,
            ),
            unique_ptr_1d7a::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatchConcat_Test>>(TestFactoryImpl::<
                        SimdShuffleTest_TryMatchConcat_Test,
                    >::internal_new_d4819(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTest_TryMatchConcat_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch32x1Shuffle_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch32x1Shuffle_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatch32x1Shuffle_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatch32x1Shuffle_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatch32x1Shuffle_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatch32x1Shuffle_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatch32x1Shuffle_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatch32x1Shuffle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatch32x1Shuffle_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatch32x1Shuffle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatch32x1Shuffle_Test_vtable {
        destroy: SimdShuffleTest_TryMatch32x1Shuffle_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatch32x1Shuffle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatch32x1Shuffle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatch32x1Shuffle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_TryMatch32x1Shuffle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut shuffle32x1: u8 = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x1Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [12, 13, 14, 15, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle32x1,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        348,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x1Shuffle({{12, 13, 14, 15}}, &shuffle32x1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x1".as_ptr(),
                &3,
                &raw const shuffle32x1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x1Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [16, 17, 18, 19, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle32x1,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x1Shuffle({{16, 17, 18, 19}}, &shuffle32x1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle32x1".as_ptr(),
                &4,
                &raw const shuffle32x1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x1Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [3, 4, 5, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle32x1,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        353,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x1Shuffle({{3, 4, 5, 6}}, &shuffle32x1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x1Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [19, 18, 17, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle32x1,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, basic_string<i8>);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        354,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x1Shuffle({{19, 18, 17, 16}}, &shuffle32x1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatch32x1Shuffle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatch32x1Shuffle_Test_test_info_() {
    *SimdShuffleTest_TryMatch32x1Shuffle_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_be9f);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TryMatch32x1Shuffle".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        346,
                    );
                    t_2.live()
                },
                GetTypeId_SimdShuffleTest(),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    346,
                ),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    346,
                ),
                unique_ptr_be9f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatch32x1Shuffle_Test>>(
                        TestFactoryImpl::<SimdShuffleTest_TryMatch32x1Shuffle_Test>::internal_new_f42bc(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SimdShuffleTest_TryMatch32x1Shuffle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch32x2Shuffle_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch32x2Shuffle_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatch32x2Shuffle_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatch32x2Shuffle_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatch32x2Shuffle_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatch32x2Shuffle_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatch32x2Shuffle_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatch32x2Shuffle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatch32x2Shuffle_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatch32x2Shuffle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatch32x2Shuffle_Test_vtable {
        destroy: SimdShuffleTest_TryMatch32x2Shuffle_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatch32x2Shuffle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatch32x2Shuffle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatch32x2Shuffle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_TryMatch32x2Shuffle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut shuffle32x2 = rt::room!([u8; 2]);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x2Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [12, 13, 14, 15, 8, 9, 10, 11, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle32x2 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        360,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x2Shuffle({{12, 13, 14, 15, 8, 9, 10, 11}}, shuffle32x2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x2[0]".as_ptr(),
                &3,
                &raw const shuffle32x2[0],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle32x2[1]".as_ptr(),
                &2,
                &raw const shuffle32x2[1],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x2Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [4, 5, 6, 7, 16, 17, 18, 19, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle32x2 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        364,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x2Shuffle({{4, 5, 6, 7, 16, 17, 18, 19}}, shuffle32x2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle32x2[0]".as_ptr(),
                &1,
                &raw const shuffle32x2[0],
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        365,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle32x2[1]".as_ptr(),
                &4,
                &raw const shuffle32x2[1],
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        366,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x2Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [3, 4, 5, 6, 16, 17, 18, 19, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle32x2 as *mut u8,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        369,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x2Shuffle({{3, 4, 5, 6, 16, 17, 18, 19}}, shuffle32x2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x2Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [4, 5, 6, 7, 19, 18, 17, 16, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle32x2 as *mut u8,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        372,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x2Shuffle({{4, 5, 6, 7, 19, 18, 17, 16}}, shuffle32x2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatch32x2Shuffle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatch32x2Shuffle_Test_test_info_() {
    *SimdShuffleTest_TryMatch32x2Shuffle_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9baf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryMatch32x2Shuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    357,
                );
                t_2.live()
            },
            GetTypeId_SimdShuffleTest(),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                357,
            ),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                357,
            ),
            unique_ptr_9baf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatch32x2Shuffle_Test>>(
                    TestFactoryImpl::<SimdShuffleTest_TryMatch32x2Shuffle_Test>::internal_new_2eb8e1cfc1e9b2c7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTest_TryMatch32x2Shuffle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch32x4Shuffle_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch32x4Shuffle_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatch32x4Shuffle_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatch32x4Shuffle_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatch32x4Shuffle_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatch32x4Shuffle_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatch32x4Shuffle_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatch32x4Shuffle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatch32x4Shuffle_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatch32x4Shuffle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatch32x4Shuffle_Test_vtable {
        destroy: SimdShuffleTest_TryMatch32x4Shuffle_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatch32x4Shuffle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatch32x4Shuffle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatch32x4Shuffle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_TryMatch32x4Shuffle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut shuffle32x4 = rt::room!([u8; 4]);
        // Match if each group of 4 bytes is from the same 32 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x4Shuffle(
                    &__Cr_array_b7f31::<u8, 16> {
                        __elems_: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19],
                    },
                    &raw mut shuffle32x4 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        380,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x4Shuffle( {{12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19}}, shuffle32x4)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x4[0]".as_ptr(),
                &3,
                &raw const shuffle32x4[0],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        381,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle32x4[1]".as_ptr(),
                &2,
                &raw const shuffle32x4[1],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle32x4[2]".as_ptr(),
                &1,
                &raw const shuffle32x4[2],
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle32x4[3]".as_ptr(),
                &4,
                &raw const shuffle32x4[3],
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        384,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        // Bytes must be in order in the 32 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x4Shuffle(
                    &__Cr_array_b7f31::<u8, 16> {
                        __elems_: [12, 13, 14, 14, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19],
                    },
                    &raw mut shuffle32x4 as *mut u8,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        388,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x4Shuffle( {{12, 13, 14, 14, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19}}, shuffle32x4)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        // Each group must start with the first byte in the 32 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x4Shuffle(
                    &__Cr_array_b7f31::<u8, 16> {
                        __elems_: [13, 14, 15, 12, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19],
                    },
                    &raw mut shuffle32x4 as *mut u8,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        392,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_24.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x4Shuffle( {{13, 14, 15, 12, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19}}, shuffle32x4)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatch32x4Shuffle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatch32x4Shuffle_Test_test_info_() {
    *SimdShuffleTest_TryMatch32x4Shuffle_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_80ca);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryMatch32x4Shuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    375,
                );
                t_2.live()
            },
            GetTypeId_SimdShuffleTest(),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                375,
            ),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                375,
            ),
            unique_ptr_80ca::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatch32x4Shuffle_Test>>(
                    TestFactoryImpl::<SimdShuffleTest_TryMatch32x4Shuffle_Test>::internal_new_05811994f8919c8c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTest_TryMatch32x4Shuffle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch32x8Shuffle_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch32x8Shuffle_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatch32x8Shuffle_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatch32x8Shuffle_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatch32x8Shuffle_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatch32x8Shuffle_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatch32x8Shuffle_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatch32x8Shuffle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatch32x8Shuffle_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatch32x8Shuffle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatch32x8Shuffle_Test_vtable {
        destroy: SimdShuffleTest_TryMatch32x8Shuffle_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatch32x8Shuffle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatch32x8Shuffle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatch32x8Shuffle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_TryMatch32x8Shuffle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(shuffle32x8, [u8; 8]);
        // Match if each group of 4 bytes is from the same 32 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x8Shuffle(
                    &__Cr_array_b7f31::<u8, 32> {
                        __elems_: [
                            12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
                            28, 29, 30, 31, 0, 1, 2, 3,
                        ],
                    },
                    shuffle32x8 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        401,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x8Shuffle( {{12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 0, 1, 2, 3}}, shuffle32x8)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x8[0]".as_ptr(),
                &3,
                &raw const (*shuffle32x8)[0],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle32x8[1]".as_ptr(),
                &2,
                &raw const (*shuffle32x8)[1],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        403,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle32x8[2]".as_ptr(),
                &1,
                &raw const (*shuffle32x8)[2],
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle32x8[3]".as_ptr(),
                &4,
                &raw const (*shuffle32x8)[3],
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        405,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"shuffle32x8[4]".as_ptr(),
                &5,
                &raw const (*shuffle32x8)[4],
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        406,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"shuffle32x8[5]".as_ptr(),
                &6,
                &raw const (*shuffle32x8)[5],
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        407,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"7".as_ptr(),
                c"shuffle32x8[6]".as_ptr(),
                &7,
                &raw const (*shuffle32x8)[6],
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        408,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"shuffle32x8[7]".as_ptr(),
                &0,
                &raw const (*shuffle32x8)[7],
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        409,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        // Bytes must be in order in the 32 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x8Shuffle(
                    &__Cr_array_b7f31::<u8, 32> {
                        __elems_: [
                            12, 13, 14, 14, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
                            28, 29, 30, 31, 0, 1, 2, 3,
                        ],
                    },
                    shuffle32x8 as *mut u8,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        414,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_32.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x8Shuffle( {{12, 13, 14, 14, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 0, 1, 2, 3}}, shuffle32x8)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        // Each group must start with the first byte in the 32 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x8Shuffle(
                    &__Cr_array_b7f31::<u8, 32> {
                        __elems_: [
                            13, 14, 15, 12, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
                            28, 29, 30, 31, 0, 1, 2, 3,
                        ],
                    },
                    shuffle32x8 as *mut u8,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        419,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_36.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x8Shuffle( {{13, 14, 15, 12, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 0, 1, 2, 3}}, shuffle32x8)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatch32x8Shuffle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatch32x8Shuffle_Test_test_info_() {
    *SimdShuffleTest_TryMatch32x8Shuffle_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_194f);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TryMatch32x8Shuffle".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        395,
                    );
                    t_2.live()
                },
                GetTypeId_SimdShuffleTest(),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    395,
                ),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    395,
                ),
                unique_ptr_194f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatch32x8Shuffle_Test>>(
                        TestFactoryImpl::<SimdShuffleTest_TryMatch32x8Shuffle_Test>::internal_new_342aa(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SimdShuffleTest_TryMatch32x8Shuffle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch32x4Reverse_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch32x4Reverse_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatch32x4Reverse_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatch32x4Reverse_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatch32x4Reverse_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatch32x4Reverse_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatch32x4Reverse_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatch32x4Reverse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatch32x4Reverse_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatch32x4Reverse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatch32x4Reverse_Test_vtable {
        destroy: SimdShuffleTest_TryMatch32x4Reverse_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatch32x4Reverse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatch32x4Reverse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatch32x4Reverse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_TryMatch32x4Reverse_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let low_rev = __Cr_array_b7f31::<u8, 16> { __elems_: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3] };
        let mut shuffle32x4 = rt::room!(__Cr_array_b7f31<u8, 4>);
        // low
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x4Shuffle(
                    &raw const low_rev,
                    __Cr_array_b7f31::<u8, 4>::data(&raw mut shuffle32x4),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        427,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Shuffle(low_rev, shuffle32x4.data())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x4[0]".as_ptr(),
                &3,
                __Cr_array_b7f31::<u8, 4>::op_index(&raw mut shuffle32x4, 0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        428,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle32x4[1]".as_ptr(),
                &2,
                __Cr_array_b7f31::<u8, 4>::op_index(&raw mut shuffle32x4, 1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        429,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle32x4[2]".as_ptr(),
                &1,
                __Cr_array_b7f31::<u8, 4>::op_index(&raw mut shuffle32x4, 2),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        430,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"shuffle32x4[3]".as_ptr(),
                &0,
                __Cr_array_b7f31::<u8, 4>::op_index(&raw mut shuffle32x4, 3),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        431,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x4Reverse(
                    __Cr_array_b7f31::<u8, 4>::data(&raw mut shuffle32x4),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        432,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Reverse(shuffle32x4.data())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"SimdShuffle::TryMatchCanonical(low_rev)".as_ptr(),
                c"SimdShuffle::CanonicalShuffle::kS32x4Reverse".as_ptr(),
                &SimdShuffle::TryMatchCanonical_array_u8_16_ref(&raw const low_rev),
                &simd_shuffle_canonical_shuffle::kS32x4Reverse,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        434,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        // high
        let mut high_rev =
            __Cr_array_b7f31::<u8, 16> { __elems_: [28, 29, 30, 31, 24, 25, 26, 27, 20, 21, 22, 23, 16, 17, 18, 19] };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x4Shuffle(
                    &raw const high_rev,
                    __Cr_array_b7f31::<u8, 4>::data(&raw mut shuffle32x4),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_27, basic_string<i8>);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        439,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Shuffle(high_rev, shuffle32x4.data())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_27.live()
                        }),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"7".as_ptr(),
                c"shuffle32x4[0]".as_ptr(),
                &7,
                __Cr_array_b7f31::<u8, 4>::op_index(&raw mut shuffle32x4, 0),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        440,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"shuffle32x4[1]".as_ptr(),
                &6,
                __Cr_array_b7f31::<u8, 4>::op_index(&raw mut shuffle32x4, 1),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        441,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"shuffle32x4[2]".as_ptr(),
                &5,
                __Cr_array_b7f31::<u8, 4>::op_index(&raw mut shuffle32x4, 2),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        442,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle32x4[3]".as_ptr(),
                &4,
                __Cr_array_b7f31::<u8, 4>::op_index(&raw mut shuffle32x4, 3),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        let mut needs_swap = false;
        let mut is_swizzle = false;
        SimdShuffleTest::CanonicalizeShuffle(false, &raw mut high_rev, &raw mut needs_swap, &raw mut is_swizzle);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(needs_swap),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_43, basic_string<i8>);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        448,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_43.p(),
                                &raw const gtest_are_.assertion_result,
                                c"needs_swap".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_43.live()
                        }),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(is_swizzle),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_47, basic_string<i8>);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        449,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_47.p(),
                                &raw const gtest_are_.assertion_result,
                                c"is_swizzle".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_47.live()
                        }),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x4Shuffle(
                    &raw const high_rev,
                    __Cr_array_b7f31::<u8, 4>::data(&raw mut shuffle32x4),
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_51, basic_string<i8>);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        450,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_51.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Shuffle(high_rev, shuffle32x4.data())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_51.live()
                        }),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x4Reverse(
                    __Cr_array_b7f31::<u8, 4>::data(&raw mut shuffle32x4),
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_55, basic_string<i8>);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        451,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_55.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Reverse(shuffle32x4.data())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_55.live()
                        }),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"SimdShuffle::TryMatchCanonical(high_rev)".as_ptr(),
                c"SimdShuffle::CanonicalShuffle::kS32x4Reverse".as_ptr(),
                &SimdShuffle::TryMatchCanonical_array_u8_16_ref(&raw const high_rev),
                &simd_shuffle_canonical_shuffle::kS32x4Reverse,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_56, Message);
                    rt::temp!(t_58, AssertHelper);
                    Message::ctor(t_56.p());
                    let a_57 = t_56.live() as *const Message;
                    AssertHelper::ctor(
                        t_58.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_58.live(), a_57);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatch32x4Reverse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatch32x4Reverse_Test_test_info_() {
    *SimdShuffleTest_TryMatch32x4Reverse_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_91ae);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TryMatch32x4Reverse".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        422,
                    );
                    t_2.live()
                },
                GetTypeId_SimdShuffleTest(),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    422,
                ),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    422,
                ),
                unique_ptr_91ae::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatch32x4Reverse_Test>>(
                        TestFactoryImpl::<SimdShuffleTest_TryMatch32x4Reverse_Test>::internal_new_c8b75(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SimdShuffleTest_TryMatch32x4Reverse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test),
    pub Setup:
        unsafe fn(*mut SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test_vtable {
        destroy: SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut shuffle32x4 = rt::room!([u8; 4]);
        let mut from: u8 = 0;
        let mut to: u8 = 0;
        // low
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x4Shuffle(
                    &__Cr_array_b7f31::<u8, 16> {
                        __elems_: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
                    },
                    &raw mut shuffle32x4 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        463,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x4Shuffle( {{12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15}}, shuffle32x4)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x4[0]".as_ptr(),
                &3,
                &raw const shuffle32x4[0],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        464,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle32x4[1]".as_ptr(),
                &1,
                &raw const shuffle32x4[1],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        465,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle32x4[2]".as_ptr(),
                &2,
                &raw const shuffle32x4[2],
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        466,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x4[3]".as_ptr(),
                &3,
                &raw const shuffle32x4[3],
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        467,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x4OneLaneSwizzle(
                    &raw mut shuffle32x4 as *const u8,
                    &raw mut from,
                    &raw mut to,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        468,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4OneLaneSwizzle(shuffle32x4, &from, &to)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(&raw mut gtest_ar, c"from".as_ptr(), c"3".as_ptr(), &raw const from, &3);
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        469,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(&raw mut gtest_ar, c"to".as_ptr(), c"0".as_ptr(), &raw const to, &0);
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        470,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        // high
        let mut high_one =
            __Cr_array_b7f31::<u8, 16> { __elems_: [16, 17, 18, 19, 20, 21, 22, 23, 20, 21, 22, 23, 28, 29, 30, 31] };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x4Shuffle(
                    &raw const high_one,
                    &raw mut shuffle32x4 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_30, basic_string<i8>);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        475,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_30.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Shuffle(high_one, shuffle32x4)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_30.live()
                        }),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle32x4[0]".as_ptr(),
                &4,
                &raw const shuffle32x4[0],
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        476,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"shuffle32x4[1]".as_ptr(),
                &5,
                &raw const shuffle32x4[1],
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"shuffle32x4[2]".as_ptr(),
                &5,
                &raw const shuffle32x4[2],
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        478,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"7".as_ptr(),
                c"shuffle32x4[3]".as_ptr(),
                &7,
                &raw const shuffle32x4[3],
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        479,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        let mut needs_swap = false;
        let mut is_swizzle = false;
        SimdShuffleTest::CanonicalizeShuffle(false, &raw mut high_one, &raw mut needs_swap, &raw mut is_swizzle);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(needs_swap),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, basic_string<i8>);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        484,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"needs_swap".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(is_swizzle),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_50, basic_string<i8>);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        485,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_50.p(),
                                &raw const gtest_are_.assertion_result,
                                c"is_swizzle".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_50.live()
                        }),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x4Shuffle(
                    &raw const high_one,
                    &raw mut shuffle32x4 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_54, basic_string<i8>);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        486,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_54.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Shuffle(high_one, shuffle32x4)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_54.live()
                        }),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x4OneLaneSwizzle(
                    &raw mut shuffle32x4 as *const u8,
                    &raw mut from,
                    &raw mut to,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_58, basic_string<i8>);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        487,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_58.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4OneLaneSwizzle(shuffle32x4, &from, &to)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_58.live()
                        }),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(&raw mut gtest_ar, c"from".as_ptr(), c"1".as_ptr(), &raw const from, &1);
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_59, Message);
                    rt::temp!(t_61, AssertHelper);
                    Message::ctor(t_59.p());
                    let a_60 = t_59.live() as *const Message;
                    AssertHelper::ctor(
                        t_61.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        488,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_61.live(), a_60);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(&raw mut gtest_ar, c"to".as_ptr(), c"2".as_ptr(), &raw const to, &2);
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_62, Message);
                    rt::temp!(t_64, AssertHelper);
                    Message::ctor(t_62.p());
                    let a_63 = t_62.live() as *const Message;
                    AssertHelper::ctor(
                        t_64.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        489,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_64.live(), a_63);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test_test_info_() {
    *SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e6af);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryMatch32x4OneLaneSwizzle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    456,
                );
                t_2.live()
            },
            GetTypeId_SimdShuffleTest(),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                456,
            ),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                456,
            ),
            unique_ptr_e6af::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test>>(
                    TestFactoryImpl::<SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test>::internal_new_5cd3c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTest_TryMatch32x4OneLaneSwizzle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch16x1Shuffle_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch16x1Shuffle_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatch16x1Shuffle_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatch16x1Shuffle_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatch16x1Shuffle_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatch16x1Shuffle_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatch16x1Shuffle_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatch16x1Shuffle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatch16x1Shuffle_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatch16x1Shuffle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatch16x1Shuffle_Test_vtable {
        destroy: SimdShuffleTest_TryMatch16x1Shuffle_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatch16x1Shuffle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatch16x1Shuffle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatch16x1Shuffle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_TryMatch16x1Shuffle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut shuffle16x1: u8 = 0;
        // Match if each group of 2 bytes is from the same 16 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x1Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [12, 13, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x1,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        495,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x1Shuffle({{12, 13}}, &shuffle16x1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"shuffle16x1".as_ptr(),
                &6,
                &raw const shuffle16x1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        496,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x1Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [26, 27, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x1,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        497,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x1Shuffle({{26, 27}}, &shuffle16x1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"13".as_ptr(),
                c"shuffle16x1".as_ptr(),
                &13,
                &raw const shuffle16x1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        498,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        // Bytes must be in order in the 16 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x1Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x1,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        501,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x1Shuffle({{1, 2}}, &shuffle16x1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        // Each group must start with the first byte in the 16 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x1Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [25, 26, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x1,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, basic_string<i8>);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        503,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x1Shuffle({{25, 26}}, &shuffle16x1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatch16x1Shuffle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatch16x1Shuffle_Test_test_info_() {
    *SimdShuffleTest_TryMatch16x1Shuffle_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3a9f);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TryMatch16x1Shuffle".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        492,
                    );
                    t_2.live()
                },
                GetTypeId_SimdShuffleTest(),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    492,
                ),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    492,
                ),
                unique_ptr_3a9f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatch16x1Shuffle_Test>>(
                        TestFactoryImpl::<SimdShuffleTest_TryMatch16x1Shuffle_Test>::internal_new_53b58(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SimdShuffleTest_TryMatch16x1Shuffle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch16x2Shuffle_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch16x2Shuffle_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatch16x2Shuffle_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatch16x2Shuffle_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatch16x2Shuffle_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatch16x2Shuffle_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatch16x2Shuffle_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatch16x2Shuffle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatch16x2Shuffle_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatch16x2Shuffle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatch16x2Shuffle_Test_vtable {
        destroy: SimdShuffleTest_TryMatch16x2Shuffle_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatch16x2Shuffle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatch16x2Shuffle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatch16x2Shuffle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_TryMatch16x2Shuffle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut shuffle16x2 = rt::room!([u8; 2]);
        // Match if each group of 2 bytes is from the same 16 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x2Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [12, 13, 30, 31, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x2 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        509,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x2Shuffle({{12, 13, 30, 31}}, shuffle16x2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"shuffle16x2[0]".as_ptr(),
                &6,
                &raw const shuffle16x2[0],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        510,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"15".as_ptr(),
                c"shuffle16x2[1]".as_ptr(),
                &15,
                &raw const shuffle16x2[1],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        511,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x2Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [8, 9, 26, 27, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x2 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        512,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x2Shuffle({{8, 9, 26, 27}}, shuffle16x2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle16x2[0]".as_ptr(),
                &4,
                &raw const shuffle16x2[0],
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        513,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"13".as_ptr(),
                c"shuffle16x2[1]".as_ptr(),
                &13,
                &raw const shuffle16x2[1],
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        514,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x2Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [4, 5, 22, 23, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x2 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        516,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x2Shuffle({{4, 5, 22, 23}}, shuffle16x2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle16x2[0]".as_ptr(),
                &2,
                &raw const shuffle16x2[0],
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        517,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"11".as_ptr(),
                c"shuffle16x2[1]".as_ptr(),
                &11,
                &raw const shuffle16x2[1],
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        518,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x2Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [16, 17, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x2 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_34, basic_string<i8>);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        519,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_34.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x2Shuffle({{16, 17, 2, 3}}, shuffle16x2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_34.live()
                        }),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"shuffle16x2[0]".as_ptr(),
                &8,
                &raw const shuffle16x2[0],
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        520,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle16x2[1]".as_ptr(),
                &1,
                &raw const shuffle16x2[1],
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        521,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        // Bytes must be in order in the 16 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x2Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [12, 13, 11, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x2 as *mut u8,
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        524,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x2Shuffle({{12, 13, 11, 11}}, shuffle16x2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        // Each group must start with the first byte in the 16 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x2Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [1, 0, 3, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x2 as *mut u8,
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, basic_string<i8>);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        526,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x2Shuffle({{1, 0, 3, 2}}, shuffle16x2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatch16x2Shuffle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatch16x2Shuffle_Test_test_info_() {
    *SimdShuffleTest_TryMatch16x2Shuffle_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3d9d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TryMatch16x2Shuffle".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        506,
                    );
                    t_2.live()
                },
                GetTypeId_SimdShuffleTest(),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    506,
                ),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    506,
                ),
                unique_ptr_3d9d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatch16x2Shuffle_Test>>(
                        TestFactoryImpl::<SimdShuffleTest_TryMatch16x2Shuffle_Test>::internal_new_66041(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SimdShuffleTest_TryMatch16x2Shuffle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch16x4Shuffle_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch16x4Shuffle_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatch16x4Shuffle_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatch16x4Shuffle_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatch16x4Shuffle_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatch16x4Shuffle_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatch16x4Shuffle_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatch16x4Shuffle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatch16x4Shuffle_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatch16x4Shuffle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatch16x4Shuffle_Test_vtable {
        destroy: SimdShuffleTest_TryMatch16x4Shuffle_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatch16x4Shuffle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatch16x4Shuffle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatch16x4Shuffle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_TryMatch16x4Shuffle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut shuffle16x4 = rt::room!([u8; 4]);
        // Match if each group of 2 bytes is from the same 16 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x4Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [12, 13, 30, 31, 8, 9, 26, 27, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x4 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        533,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x4Shuffle({{12, 13, 30, 31, 8, 9, 26, 27}}, shuffle16x4)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"shuffle16x4[0]".as_ptr(),
                &6,
                &raw const shuffle16x4[0],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        534,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"15".as_ptr(),
                c"shuffle16x4[1]".as_ptr(),
                &15,
                &raw const shuffle16x4[1],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        535,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle16x4[2]".as_ptr(),
                &4,
                &raw const shuffle16x4[2],
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        536,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"13".as_ptr(),
                c"shuffle16x4[3]".as_ptr(),
                &13,
                &raw const shuffle16x4[3],
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        537,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x4Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [4, 5, 22, 23, 16, 17, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x4 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        539,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x4Shuffle({{4, 5, 22, 23, 16, 17, 2, 3}}, shuffle16x4)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle16x4[0]".as_ptr(),
                &2,
                &raw const shuffle16x4[0],
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        540,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"11".as_ptr(),
                c"shuffle16x4[1]".as_ptr(),
                &11,
                &raw const shuffle16x4[1],
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        541,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"shuffle16x4[2]".as_ptr(),
                &8,
                &raw const shuffle16x4[2],
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        542,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle16x4[3]".as_ptr(),
                &1,
                &raw const shuffle16x4[3],
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        543,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        // Bytes must be in order in the 16 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x4Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [12, 13, 30, 30, 8, 9, 26, 27, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x4 as *mut u8,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        547,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x4Shuffle({{12, 13, 30, 30, 8, 9, 26, 27}}, shuffle16x4)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        // Each group must start with the first byte in the 16 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x4Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [12, 13, 31, 30, 8, 9, 26, 27, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle16x4 as *mut u8,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        550,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x4Shuffle({{12, 13, 31, 30, 8, 9, 26, 27}}, shuffle16x4)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatch16x4Shuffle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatch16x4Shuffle_Test_test_info_() {
    *SimdShuffleTest_TryMatch16x4Shuffle_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_441e_d441e);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TryMatch16x4Shuffle".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        529,
                    );
                    t_2.live()
                },
                GetTypeId_SimdShuffleTest(),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    529,
                ),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    529,
                ),
                __Cr_unique_ptr_441e_d441e::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatch16x4Shuffle_Test>>(
                        TestFactoryImpl::<SimdShuffleTest_TryMatch16x4Shuffle_Test>::internal_new_bf410(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SimdShuffleTest_TryMatch16x4Shuffle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch16x8Shuffle_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatch16x8Shuffle_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatch16x8Shuffle_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatch16x8Shuffle_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatch16x8Shuffle_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatch16x8Shuffle_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatch16x8Shuffle_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatch16x8Shuffle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatch16x8Shuffle_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatch16x8Shuffle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatch16x8Shuffle_Test_vtable {
        destroy: SimdShuffleTest_TryMatch16x8Shuffle_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatch16x8Shuffle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatch16x8Shuffle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatch16x8Shuffle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_TryMatch16x8Shuffle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(shuffle16x8, [u8; 8]);
        // Match if each group of 2 bytes is from the same 16 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x8Shuffle(
                    &__Cr_array_b7f31::<u8, 16> {
                        __elems_: [12, 13, 30, 31, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3],
                    },
                    shuffle16x8 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        558,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"TryMatch16x8Shuffle( {{12, 13, 30, 31, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3}}, shuffle16x8)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"shuffle16x8[0]".as_ptr(),
                &6,
                &raw const (*shuffle16x8)[0],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        559,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"15".as_ptr(),
                c"shuffle16x8[1]".as_ptr(),
                &15,
                &raw const (*shuffle16x8)[1],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        560,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle16x8[2]".as_ptr(),
                &4,
                &raw const (*shuffle16x8)[2],
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        561,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"13".as_ptr(),
                c"shuffle16x8[3]".as_ptr(),
                &13,
                &raw const (*shuffle16x8)[3],
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        562,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle16x8[4]".as_ptr(),
                &2,
                &raw const (*shuffle16x8)[4],
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        563,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"11".as_ptr(),
                c"shuffle16x8[5]".as_ptr(),
                &11,
                &raw const (*shuffle16x8)[5],
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        564,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"shuffle16x8[6]".as_ptr(),
                &8,
                &raw const (*shuffle16x8)[6],
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        565,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle16x8[7]".as_ptr(),
                &1,
                &raw const (*shuffle16x8)[7],
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        566,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        // Bytes must be in order in the 16 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x8Shuffle(
                    &__Cr_array_b7f31::<u8, 16> {
                        __elems_: [12, 13, 30, 30, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3],
                    },
                    shuffle16x8 as *mut u8,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        570,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_32.p(), &raw const gtest_are_.assertion_result, c"TryMatch16x8Shuffle( {{12, 13, 30, 30, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3}}, shuffle16x8)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        // Each group must start with the first byte in the 16 bit lane.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch16x8Shuffle(
                    &__Cr_array_b7f31::<u8, 16> {
                        __elems_: [12, 13, 31, 30, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3],
                    },
                    shuffle16x8 as *mut u8,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        574,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_36.p(), &raw const gtest_are_.assertion_result, c"TryMatch16x8Shuffle( {{12, 13, 31, 30, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3}}, shuffle16x8)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatch16x8Shuffle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatch16x8Shuffle_Test_test_info_() {
    *SimdShuffleTest_TryMatch16x8Shuffle_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8416);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TryMatch16x8Shuffle".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        553,
                    );
                    t_2.live()
                },
                GetTypeId_SimdShuffleTest(),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    553,
                ),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    553,
                ),
                unique_ptr_8416::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatch16x8Shuffle_Test>>(
                        TestFactoryImpl::<SimdShuffleTest_TryMatch16x8Shuffle_Test>::internal_new_79340(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SimdShuffleTest_TryMatch16x8Shuffle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatchBlend_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatchBlend_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatchBlend_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatchBlend_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatchBlend_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatchBlend_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatchBlend_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatchBlend_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatchBlend_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatchBlend_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatchBlend_Test_vtable {
        destroy: SimdShuffleTest_TryMatchBlend_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatchBlend_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatchBlend_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatchBlend_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SimdShuffleTest_TryMatchBlend_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Match if each byte remains in place.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchBlend(&__Cr_array_b7f31::<
                    u8,
                    16,
                > {
                    __elems_: [0, 17, 2, 19, 4, 21, 6, 23, 8, 25, 10, 27, 12, 29, 14, 31],
                })),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        580,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchBlend( {{0, 17, 2, 19, 4, 21, 6, 23, 8, 25, 10, 27, 12, 29, 14, 31}})"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Identity is a blend.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchBlend(&__Cr_array_b7f31::<
                    u8,
                    16,
                > {
                    __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
                })),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        583,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchBlend({{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15}})".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // Even one lane out of place is not a blend.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchBlend(&__Cr_array_b7f31::<
                    u8,
                    16,
                > {
                    __elems_: [1, 17, 2, 19, 4, 21, 6, 23, 8, 25, 10, 27, 12, 29, 14, 31],
                })),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        586,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchBlend( {{1, 17, 2, 19, 4, 21, 6, 23, 8, 25, 10, 27, 12, 29, 14, 31}})"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatchBlend_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatchBlend_Test_test_info_() {
    *SimdShuffleTest_TryMatchBlend_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e65c_8e65c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryMatchBlend".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    577,
                );
                t_2.live()
            },
            GetTypeId_SimdShuffleTest(),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                577,
            ),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                577,
            ),
            __Cr_unique_ptr_e65c_8e65c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatchBlend_Test>>(TestFactoryImpl::<
                    SimdShuffleTest_TryMatchBlend_Test,
                >::internal_new_96f34(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTest_TryMatchBlend_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_PairwiseReduce_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_PairwiseReduce_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_PairwiseReduce_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_PairwiseReduce_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_PairwiseReduce_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_PairwiseReduce_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_PairwiseReduce_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_PairwiseReduce_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_PairwiseReduce_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_PairwiseReduce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_PairwiseReduce_Test_vtable {
        destroy: SimdShuffleTest_PairwiseReduce_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_PairwiseReduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_PairwiseReduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_PairwiseReduce_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SimdShuffleTest_PairwiseReduce_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut shuffle64x2 = rt::room!([u8; 2]);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch64x2Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7] },
                    &raw mut shuffle64x2 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        592,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"TryMatch64x2Shuffle( {{8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7}}, shuffle64x2)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffle::TryMatch64x2Reduce(
                    &raw mut shuffle64x2 as *const u8,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        593,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch64x2Reduce(shuffle64x2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffle::TryMatch32x4PairwiseReduce(
                    SimdShuffleTest_PairwiseReduce_Test_TestBody_pairwise_32x4.p() as *const u8,
                    SimdShuffleTest_PairwiseReduce_Test_TestBody_pairwise_32x2.p() as *const u8,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        600,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch32x4PairwiseReduce(pairwise_32x4, pairwise_32x2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static SimdShuffleTest_PairwiseReduce_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_PairwiseReduce_Test_test_info_() {
    *SimdShuffleTest_PairwiseReduce_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_431b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PairwiseReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    589,
                );
                t_2.live()
            },
            GetTypeId_SimdShuffleTest(),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                589,
            ),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                589,
            ),
            unique_ptr_431b::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_PairwiseReduce_Test>>(TestFactoryImpl::<
                        SimdShuffleTest_PairwiseReduce_Test,
                    >::internal_new_6d615(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTest_PairwiseReduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

pub static SimdShuffleTest_PairwiseReduce_Test_TestBody_pairwise_32x4: rt::Const<[u8; 16]> =
    rt::Const::new([4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 0, 1, 2, 3]);

pub static SimdShuffleTest_PairwiseReduce_Test_TestBody_pairwise_32x2: rt::Const<[u8; 16]> =
    rt::Const::new([8, 9, 10, 11, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_UpperToLowerReduce_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_UpperToLowerReduce_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_UpperToLowerReduce_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_UpperToLowerReduce_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_UpperToLowerReduce_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_UpperToLowerReduce_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_UpperToLowerReduce_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_UpperToLowerReduce_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_UpperToLowerReduce_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_UpperToLowerReduce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_UpperToLowerReduce_Test_vtable {
        destroy: SimdShuffleTest_UpperToLowerReduce_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_UpperToLowerReduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_UpperToLowerReduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_UpperToLowerReduce_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_UpperToLowerReduce_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffle::TryMatch32x4UpperToLowerReduce(
                    SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_32x4.p() as *const u8,
                    SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_32x2.p() as *const u8,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        609,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"SimdShuffle::TryMatch32x4UpperToLowerReduce(upper_to_lower_32x4, upper_to_lower_32x2)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffle::TryMatch16x8UpperToLowerReduce(
                    SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_16x8.p() as *const u8,
                    SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_16x4.p() as *const u8,
                    SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_16x2.p() as *const u8,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        618,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_8.p(), &raw const gtest_are_.assertion_result, c"SimdShuffle::TryMatch16x8UpperToLowerReduce( upper_to_lower_16x8, upper_to_lower_16x4, upper_to_lower_16x2)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffle::TryMatch8x16UpperToLowerReduce(
                    SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_8x16.p() as *const u8,
                    SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_8x8.p() as *const u8,
                    SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_8x4.p() as *const u8,
                    SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_8x2.p() as *const u8,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        630,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_12.p(), &raw const gtest_are_.assertion_result, c"SimdShuffle::TryMatch8x16UpperToLowerReduce( upper_to_lower_8x16, upper_to_lower_8x8, upper_to_lower_8x4, upper_to_lower_8x2)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static SimdShuffleTest_UpperToLowerReduce_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_UpperToLowerReduce_Test_test_info_() {
    *SimdShuffleTest_UpperToLowerReduce_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6822);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"UpperToLowerReduce".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        603,
                    );
                    t_2.live()
                },
                GetTypeId_SimdShuffleTest(),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    603,
                ),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    603,
                ),
                unique_ptr_6822::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_UpperToLowerReduce_Test>>(
                        TestFactoryImpl::<SimdShuffleTest_UpperToLowerReduce_Test>::internal_new_9ff1a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SimdShuffleTest_UpperToLowerReduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

pub static SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_32x4: rt::Const<[u8; 16]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 0, 1, 2, 3]);

pub static SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_32x2: rt::Const<[u8; 16]> =
    rt::Const::new([4, 5, 6, 7, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3]);

pub static SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_16x8: rt::Const<[u8; 17]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 0, 1, 0, 1, 0, 1, 0]);

pub static SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_16x4: rt::Const<[u8; 16]> =
    rt::Const::new([4, 5, 6, 7, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1]);

pub static SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_16x2: rt::Const<[u8; 16]> =
    rt::Const::new([2, 3, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1]);

pub static SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_8x16: rt::Const<[u8; 17]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 0, 1, 0, 1, 0, 1, 0]);

pub static SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_8x8: rt::Const<[u8; 16]> =
    rt::Const::new([4, 5, 6, 7, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1]);

pub static SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_8x4: rt::Const<[u8; 16]> =
    rt::Const::new([2, 3, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1]);

pub static SimdShuffleTest_UpperToLowerReduce_Test_TestBody_upper_to_lower_8x2: rt::Const<[u8; 16]> =
    rt::Const::new([1, 0, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_Shuffle64x1_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_Shuffle64x1_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_Shuffle64x1_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_Shuffle64x1_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_Shuffle64x1_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_Shuffle64x1_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_Shuffle64x1_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_Shuffle64x1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_Shuffle64x1_Test_VTABLE: rt::Const<(rt::VTable<SimdShuffleTest_Shuffle64x1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimdShuffleTest_Shuffle64x1_Test_vtable {
            destroy: SimdShuffleTest_Shuffle64x1_Test::dtor,
            delete: |p0| unsafe {
                SimdShuffleTest_Shuffle64x1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SimdShuffleTest_Shuffle64x1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SimdShuffleTest_Shuffle64x1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SimdShuffleTest_Shuffle64x1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut shuffle64x1: u8 = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch64x1Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [24, 25, 26, 27, 28, 29, 30, 31, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle64x1,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        636,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch64x1Shuffle({{24, 25, 26, 27, 28, 29, 30, 31}}, &shuffle64x1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle64x1".as_ptr(),
                &3,
                &raw const shuffle64x1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        637,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch64x1Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [8, 9, 10, 11, 12, 13, 14, 15, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle64x1,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        639,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch64x1Shuffle({{8, 9, 10, 11, 12, 13, 14, 15}}, &shuffle64x1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle64x1".as_ptr(),
                &1,
                &raw const shuffle64x1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        640,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch64x1Shuffle(
                    &__Cr_array_b7f31::<u8, 16> { __elems_: [1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 0, 0, 0, 0, 0, 0] },
                    &raw mut shuffle64x1,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        642,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch64x1Shuffle({{1, 2, 3, 4, 5, 6, 7, 8}}, &shuffle64x1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
    }
}

pub static SimdShuffleTest_Shuffle64x1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_Shuffle64x1_Test_test_info_() {
    *SimdShuffleTest_Shuffle64x1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_016d_f016d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Shuffle64x1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    633,
                );
                t_2.live()
            },
            GetTypeId_SimdShuffleTest(),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                633,
            ),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                633,
            ),
            __Cr_unique_ptr_016d_f016d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_Shuffle64x1_Test>>(TestFactoryImpl::<
                    SimdShuffleTest_Shuffle64x1_Test,
                >::internal_new_2f157(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTest_Shuffle64x1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_Shuffle64x2_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_Shuffle64x2_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_Shuffle64x2_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_Shuffle64x2_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_Shuffle64x2_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_Shuffle64x2_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_Shuffle64x2_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_Shuffle64x2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_Shuffle64x2_Test_VTABLE: rt::Const<(rt::VTable<SimdShuffleTest_Shuffle64x2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimdShuffleTest_Shuffle64x2_Test_vtable {
            destroy: SimdShuffleTest_Shuffle64x2_Test::dtor,
            delete: |p0| unsafe {
                SimdShuffleTest_Shuffle64x2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SimdShuffleTest_Shuffle64x2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SimdShuffleTest_Shuffle64x2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SimdShuffleTest_Shuffle64x2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(shuffle64x2, __Cr_array_b7f31<u8, 8>);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffle::TryMatch64x2Shuffle(
                    SimdShuffleTest_Shuffle64x2_Test_TestBody_identity_64x2.p() as *const u8,
                    __Cr_array_b7f31::<u8, 8>::data(shuffle64x2),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        650,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch64x2Shuffle(identity_64x2, shuffle64x2.data())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle64x2[0]".as_ptr(),
                c"0".as_ptr(),
                __Cr_array_b7f31::<u8, 8>::op_index(shuffle64x2, 0),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        651,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle64x2[1]".as_ptr(),
                c"1".as_ptr(),
                __Cr_array_b7f31::<u8, 8>::op_index(shuffle64x2, 1),
                &1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        652,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffle::TryMatch64x2Shuffle(
                    SimdShuffleTest_Shuffle64x2_Test_TestBody_shuffle_1_3.p() as *const u8,
                    __Cr_array_b7f31::<u8, 8>::data(shuffle64x2),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        657,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch64x2Shuffle(shuffle_1_3, shuffle64x2.data())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle64x2[0]".as_ptr(),
                c"1".as_ptr(),
                __Cr_array_b7f31::<u8, 8>::op_index(shuffle64x2, 0),
                &1,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        658,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle64x2[1]".as_ptr(),
                c"3".as_ptr(),
                __Cr_array_b7f31::<u8, 8>::op_index(shuffle64x2, 1),
                &3,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        659,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffle::TryMatch64x2Shuffle(
                    SimdShuffleTest_Shuffle64x2_Test_TestBody_rev_64x2.p() as *const u8,
                    __Cr_array_b7f31::<u8, 8>::data(shuffle64x2),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        663,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch64x2Shuffle(rev_64x2, shuffle64x2.data())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle64x2[0]".as_ptr(),
                c"1".as_ptr(),
                __Cr_array_b7f31::<u8, 8>::op_index(shuffle64x2, 0),
                &1,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        664,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle64x2[1]".as_ptr(),
                c"0".as_ptr(),
                __Cr_array_b7f31::<u8, 8>::op_index(shuffle64x2, 1),
                &0,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        665,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffle::TryMatch64x2Shuffle(
                    SimdShuffleTest_Shuffle64x2_Test_TestBody_dup0_64x2.p() as *const u8,
                    __Cr_array_b7f31::<u8, 8>::data(shuffle64x2),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_34, basic_string<i8>);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        669,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_34.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch64x2Shuffle(dup0_64x2, shuffle64x2.data())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_34.live()
                        }),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle64x2[0]".as_ptr(),
                c"0".as_ptr(),
                __Cr_array_b7f31::<u8, 8>::op_index(shuffle64x2, 0),
                &0,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        670,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle64x2[1]".as_ptr(),
                c"0".as_ptr(),
                __Cr_array_b7f31::<u8, 8>::op_index(shuffle64x2, 1),
                &0,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        671,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffle::TryMatch64x2Shuffle(
                    SimdShuffleTest_Shuffle64x2_Test_TestBody_dup1_64x2.p() as *const u8,
                    __Cr_array_b7f31::<u8, 8>::data(shuffle64x2),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        675,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch64x2Shuffle(dup1_64x2, shuffle64x2.data())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle64x2[0]".as_ptr(),
                c"1".as_ptr(),
                __Cr_array_b7f31::<u8, 8>::op_index(shuffle64x2, 0),
                &1,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        676,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle64x2[1]".as_ptr(),
                c"1".as_ptr(),
                __Cr_array_b7f31::<u8, 8>::op_index(shuffle64x2, 1),
                &1,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        677,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
    }
}

pub static SimdShuffleTest_Shuffle64x2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_Shuffle64x2_Test_test_info_() {
    *SimdShuffleTest_Shuffle64x2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a7d2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Shuffle64x2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    645,
                );
                t_2.live()
            },
            GetTypeId_SimdShuffleTest(),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                645,
            ),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                645,
            ),
            unique_ptr_a7d2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_Shuffle64x2_Test>>(TestFactoryImpl::<
                    SimdShuffleTest_Shuffle64x2_Test,
                >::internal_new_fb830(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTest_Shuffle64x2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

pub static SimdShuffleTest_Shuffle64x2_Test_TestBody_identity_64x2: rt::Const<[u8; 16]> =
    rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);

pub static SimdShuffleTest_Shuffle64x2_Test_TestBody_shuffle_1_3: rt::Const<[u8; 16]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 28, 29, 30, 31]);

pub static SimdShuffleTest_Shuffle64x2_Test_TestBody_rev_64x2: rt::Const<[u8; 16]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7]);

pub static SimdShuffleTest_Shuffle64x2_Test_TestBody_dup0_64x2: rt::Const<[u8; 16]> =
    rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7]);

pub static SimdShuffleTest_Shuffle64x2_Test_TestBody_dup1_64x2: rt::Const<[u8; 16]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 8, 9, 10, 11, 12, 13, 14, 15]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_CanonicalMatchers_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_CanonicalMatchers_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_CanonicalMatchers_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_CanonicalMatchers_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_CanonicalMatchers_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_CanonicalMatchers_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_CanonicalMatchers_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_CanonicalMatchers_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_CanonicalMatchers_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_CanonicalMatchers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_CanonicalMatchers_Test_vtable {
        destroy: SimdShuffleTest_CanonicalMatchers_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_CanonicalMatchers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_CanonicalMatchers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_CanonicalMatchers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SimdShuffleTest_CanonicalMatchers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut begin_1 = __Cr_array_b7f31::<pair_CanonicalShuffle_d4f0, 31>::begin_const(
            SimdShuffleTest_CanonicalMatchers_Test_TestBody_test_shuffles.p(),
        );
        let end_1 = __Cr_array_b7f31::<pair_CanonicalShuffle_d4f0, 31>::end_const(
            SimdShuffleTest_CanonicalMatchers_Test_TestBody_test_shuffles.p(),
        );
        while !__Cr_op_eq_T_T_1f82b::<pair_CanonicalShuffle_d4f0>(begin_1, end_1) {
            let parts = begin_1.op_deref();
            let canonical = __Cr_get_T_604_b0417::<SimdShuffle_CanonicalShuffle, __Cr_array_b7f31<u8, 16>>(parts);
            let shuffle = __Cr_get_T_604_94f2d::<SimdShuffle_CanonicalShuffle, __Cr_array_b7f31<u8, 16>>(parts);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                    &raw mut gtest_ar,
                    c"canonical".as_ptr(),
                    c"SimdShuffle::TryMatchCanonical(shuffle)".as_ptr(),
                    canonical,
                    &SimdShuffle::TryMatchCanonical_array_u8_16_ref(shuffle),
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            750,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            __wrap_iter::<*const pair_CanonicalShuffle_d4f0>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
    }
}

pub static SimdShuffleTest_CanonicalMatchers_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_CanonicalMatchers_Test_test_info_() {
    *SimdShuffleTest_CanonicalMatchers_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_bd9a);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CanonicalMatchers".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        680,
                    );
                    t_2.live()
                },
                GetTypeId_SimdShuffleTest(),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    680,
                ),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    680,
                ),
                unique_ptr_bd9a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_CanonicalMatchers_Test>>(
                        TestFactoryImpl::<SimdShuffleTest_CanonicalMatchers_Test>::internal_new_88762(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SimdShuffleTest_CanonicalMatchers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

pub static SimdShuffleTest_CanonicalMatchers_Test_TestBody_test_shuffles: rt::Const<
    __Cr_array_b7f31<pair_CanonicalShuffle_d4f0, 31>,
> = rt::Const::new(__Cr_array_b7f31::<pair_CanonicalShuffle_d4f0, 31> {
    __elems_: [
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kIdentity,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kUnknown,
            second: __Cr_array_b7f31::<u8, 16> {
                __elems_: [0, 1, 2, 3, 16, 17, 18, 19, 16, 17, 18, 19, 20, 21, 22, 23],
            },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS64x2ReverseBytes,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10, 9, 8] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS64x2Reverse,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS64x2Even,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS64x2Odd,
            second: __Cr_array_b7f31::<u8, 16> {
                __elems_: [8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 28, 29, 30, 31],
            },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS32x4ReverseBytes,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS32x4Reverse,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS32x4InterleaveLowHalves,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [0, 1, 2, 3, 16, 17, 18, 19, 4, 5, 6, 7, 20, 21, 22, 23] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS32x4InterleaveHighHalves,
            second: __Cr_array_b7f31::<u8, 16> {
                __elems_: [8, 9, 10, 11, 24, 25, 26, 27, 12, 13, 14, 15, 28, 29, 30, 31],
            },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS32x4Even,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS32x4Odd,
            second: __Cr_array_b7f31::<u8, 16> {
                __elems_: [4, 5, 6, 7, 12, 13, 14, 15, 20, 21, 22, 23, 28, 29, 30, 31],
            },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS32x4TransposeEven,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [0, 1, 2, 3, 16, 17, 18, 19, 8, 9, 10, 11, 24, 25, 26, 27] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS32x4TransposeOdd,
            second: __Cr_array_b7f31::<u8, 16> {
                __elems_: [4, 5, 6, 7, 20, 21, 22, 23, 12, 13, 14, 15, 28, 29, 30, 31],
            },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS16x8ReverseBytes,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [1, 0, 3, 2, 5, 4, 7, 6, 9, 8, 11, 10, 13, 12, 15, 14] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS16x8InterleaveLowHalves,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [0, 1, 16, 17, 2, 3, 18, 19, 4, 5, 20, 21, 6, 7, 22, 23] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS16x8InterleaveHighHalves,
            second: __Cr_array_b7f31::<u8, 16> {
                __elems_: [8, 9, 24, 25, 10, 11, 26, 27, 12, 13, 28, 29, 14, 15, 30, 31],
            },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS16x8Even,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [0, 1, 4, 5, 8, 9, 12, 13, 16, 17, 20, 21, 24, 25, 28, 29] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS16x8Odd,
            second: __Cr_array_b7f31::<u8, 16> {
                __elems_: [2, 3, 6, 7, 10, 11, 14, 15, 18, 19, 22, 23, 26, 27, 30, 31],
            },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS16x8TransposeEven,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [0, 1, 16, 17, 4, 5, 20, 21, 8, 9, 24, 25, 12, 13, 28, 29] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS16x8TransposeOdd,
            second: __Cr_array_b7f31::<u8, 16> {
                __elems_: [2, 3, 18, 19, 6, 7, 22, 23, 10, 11, 26, 27, 14, 15, 30, 31],
            },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS16x8TopBottomInterleave,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [0, 1, 8, 9, 2, 3, 10, 11, 4, 5, 12, 13, 6, 7, 14, 15] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS8x16InterleaveLowHalves,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS8x16InterleaveHighHalves,
            second: __Cr_array_b7f31::<u8, 16> {
                __elems_: [8, 24, 9, 25, 10, 26, 11, 27, 12, 28, 13, 29, 14, 30, 15, 31],
            },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS8x16Even,
            second: __Cr_array_b7f31::<u8, 16> {
                __elems_: [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
            },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS8x16Odd,
            second: __Cr_array_b7f31::<u8, 16> {
                __elems_: [1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31],
            },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS8x16TransposeEven,
            second: __Cr_array_b7f31::<u8, 16> {
                __elems_: [0, 16, 2, 18, 4, 20, 6, 22, 8, 24, 10, 26, 12, 28, 14, 30],
            },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS8x16TransposeOdd,
            second: __Cr_array_b7f31::<u8, 16> {
                __elems_: [1, 17, 3, 19, 5, 21, 7, 23, 9, 25, 11, 27, 13, 29, 15, 31],
            },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS32x2Reverse,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS16x4Reverse,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [6, 7, 4, 5, 2, 3, 0, 1, 14, 15, 12, 13, 10, 11, 8, 9] },
        },
        pair_CanonicalShuffle_d4f0 {
            first: simd_shuffle_canonical_shuffle::kS16x2Reverse,
            second: __Cr_array_b7f31::<u8, 16> { __elems_: [2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13] },
        },
    ],
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_CanonicalHalfSizeMatchers_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_CanonicalHalfSizeMatchers_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_CanonicalHalfSizeMatchers_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_CanonicalHalfSizeMatchers_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_CanonicalHalfSizeMatchers_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_CanonicalHalfSizeMatchers_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_CanonicalHalfSizeMatchers_Test),
    pub Setup:
        unsafe fn(*mut SimdShuffleTest_CanonicalHalfSizeMatchers_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_CanonicalHalfSizeMatchers_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_CanonicalHalfSizeMatchers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_CanonicalHalfSizeMatchers_Test_vtable {
        destroy: SimdShuffleTest_CanonicalHalfSizeMatchers_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_CanonicalHalfSizeMatchers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_CanonicalHalfSizeMatchers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_CanonicalHalfSizeMatchers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SimdShuffleTest_CanonicalHalfSizeMatchers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for pair in rt::each(
            __Cr_array_b7f31::<pair_CanonicalShuffle_d4ca, 34>::begin_const(
                SimdShuffleTest_CanonicalHalfSizeMatchers_Test_TestBody_test_half_shuffles.p(),
            )
            .__i_,
            __Cr_array_b7f31::<pair_CanonicalShuffle_d4ca, 34>::end_const(
                SimdShuffleTest_CanonicalHalfSizeMatchers_Test_TestBody_test_half_shuffles.p(),
            )
            .__i_,
        ) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                    &raw mut gtest_ar,
                    c"pair.first".as_ptr(),
                    c"SimdShuffle::TryMatchCanonical(pair.second)".as_ptr(),
                    &raw const (*pair).first,
                    &SimdShuffle::TryMatchCanonical_array_u8_8_ref(&raw const (*pair).second),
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            804,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }
}

pub static SimdShuffleTest_CanonicalHalfSizeMatchers_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_CanonicalHalfSizeMatchers_Test_test_info_() {
    *SimdShuffleTest_CanonicalHalfSizeMatchers_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2499);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CanonicalHalfSizeMatchers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    754,
                );
                t_2.live()
            },
            GetTypeId_SimdShuffleTest(),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                754,
            ),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                754,
            ),
            unique_ptr_2499::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_CanonicalHalfSizeMatchers_Test>>(
                    TestFactoryImpl::<SimdShuffleTest_CanonicalHalfSizeMatchers_Test>::internal_new_96f70(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTest_CanonicalHalfSizeMatchers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

pub static SimdShuffleTest_CanonicalHalfSizeMatchers_Test_TestBody_test_half_shuffles: rt::Const<
    __Cr_array_b7f31<pair_CanonicalShuffle_d4ca, 34>,
> = rt::Const::new(__Cr_array_b7f31::<pair_CanonicalShuffle_d4ca, 34> {
    __elems_: [
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kIdentity,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kUnknown,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [24, 25, 26, 27, 28, 29, 30, 31] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kUnknown,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 3, 16, 17, 19, 16, 21, 23] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS64x2Odd,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [8, 9, 10, 11, 12, 13, 14, 15] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS64x2ReverseBytes,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [7, 6, 5, 4, 3, 2, 1, 0] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS32x4Even,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 1, 2, 3, 8, 9, 10, 11] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS32x4Odd,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [4, 5, 6, 7, 12, 13, 14, 15] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS32x4InterleaveLowHalves,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 1, 2, 3, 16, 17, 18, 19] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS32x4InterleaveHighHalves,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [8, 9, 10, 11, 24, 25, 26, 27] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS32x4TransposeOdd,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [4, 5, 6, 7, 20, 21, 22, 23] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS32x4ReverseBytes,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [3, 2, 1, 0, 7, 6, 5, 4] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS32x4Reverse,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [12, 13, 14, 15, 8, 9, 10, 11] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS32x2Reverse,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [4, 5, 6, 7, 0, 1, 2, 3] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS16x4Even,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 1, 4, 5, 16, 17, 20, 21] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS16x4Odd,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [2, 3, 6, 7, 18, 19, 22, 23] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS16x8Even,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 1, 4, 5, 8, 9, 12, 13] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS16x8Odd,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [2, 3, 6, 7, 10, 11, 14, 15] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS16x8InterleaveLowHalves,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 1, 16, 17, 2, 3, 18, 19] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS16x8InterleaveHighHalves,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [8, 9, 24, 25, 10, 11, 26, 27] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS16x4InterleaveHighHalves,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [4, 5, 20, 21, 6, 7, 22, 23] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS16x8TransposeEven,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 1, 16, 17, 4, 5, 20, 21] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS16x8TransposeOdd,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [2, 3, 18, 19, 6, 7, 22, 23] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS16x8ReverseBytes,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [1, 0, 3, 2, 5, 4, 7, 6] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS16x4Reverse,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [6, 7, 4, 5, 2, 3, 0, 1] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS16x2Reverse,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [2, 3, 0, 1, 6, 7, 4, 5] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS8x8Even,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 2, 4, 6, 16, 18, 20, 22] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS8x8Odd,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [1, 3, 5, 7, 17, 19, 21, 23] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS8x16Even,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 2, 4, 6, 8, 10, 12, 14] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS8x16Odd,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [1, 3, 5, 7, 9, 11, 13, 15] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS8x16InterleaveLowHalves,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 16, 1, 17, 2, 18, 3, 19] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS8x16InterleaveHighHalves,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [8, 24, 9, 25, 10, 26, 11, 27] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS8x8InterleaveHighHalves,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [4, 20, 5, 21, 6, 22, 7, 23] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS8x16TransposeEven,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [0, 16, 2, 18, 4, 20, 6, 22] },
        },
        pair_CanonicalShuffle_d4ca {
            first: simd_shuffle_canonical_shuffle::kS8x16TransposeOdd,
            second: __Cr_array_b7f31::<u8, 8> { __elems_: [1, 17, 3, 19, 5, 21, 7, 23] },
        },
    ],
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTest_PackShuffle4_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTest_PackShuffle4_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShufflePackTest_PackShuffle4_Test),
    pub delete: unsafe fn(*mut SimdShufflePackTest_PackShuffle4_Test),
    pub SetUp: unsafe fn(*mut SimdShufflePackTest_PackShuffle4_Test),
    pub TearDown: unsafe fn(*mut SimdShufflePackTest_PackShuffle4_Test),
    pub TestBody: unsafe fn(*mut SimdShufflePackTest_PackShuffle4_Test),
    pub Setup: unsafe fn(*mut SimdShufflePackTest_PackShuffle4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShufflePackTest_PackShuffle4_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShufflePackTest_PackShuffle4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShufflePackTest_PackShuffle4_Test_vtable {
        destroy: SimdShufflePackTest_PackShuffle4_Test::dtor,
        delete: |p0| unsafe {
            SimdShufflePackTest_PackShuffle4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShufflePackTest_PackShuffle4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShufflePackTest_PackShuffle4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SimdShufflePackTest_PackShuffle4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut arr: [u8; 4] = [1, 2, 4, 8];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0b00001001".as_ptr(),
                c"SimdShuffle::PackShuffle4(arr)".as_ptr(),
                &9,
                &SimdShuffle::PackShuffle4(&raw mut arr as *mut u8),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        810,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SimdShufflePackTest_PackShuffle4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShufflePackTest_PackShuffle4_Test_test_info_() {
    *SimdShufflePackTest_PackShuffle4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_af5f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShufflePackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PackShuffle4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    808,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                808,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                808,
            ),
            unique_ptr_af5f::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SimdShufflePackTest_PackShuffle4_Test>>(TestFactoryImpl::<
                        SimdShufflePackTest_PackShuffle4_Test,
                    >::internal_new_0720f(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShufflePackTest_PackShuffle4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTest_PackBlend8_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTest_PackBlend8_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShufflePackTest_PackBlend8_Test),
    pub delete: unsafe fn(*mut SimdShufflePackTest_PackBlend8_Test),
    pub SetUp: unsafe fn(*mut SimdShufflePackTest_PackBlend8_Test),
    pub TearDown: unsafe fn(*mut SimdShufflePackTest_PackBlend8_Test),
    pub TestBody: unsafe fn(*mut SimdShufflePackTest_PackBlend8_Test),
    pub Setup: unsafe fn(*mut SimdShufflePackTest_PackBlend8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShufflePackTest_PackBlend8_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShufflePackTest_PackBlend8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShufflePackTest_PackBlend8_Test_vtable {
        destroy: SimdShufflePackTest_PackBlend8_Test::dtor,
        delete: |p0| unsafe {
            SimdShufflePackTest_PackBlend8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShufflePackTest_PackBlend8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShufflePackTest_PackBlend8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SimdShufflePackTest_PackBlend8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut arr: [u8; 8] = [0, 2, 4, 6, 8, 10, 12, 14];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0b11110000".as_ptr(),
                c"SimdShuffle::PackBlend8(arr)".as_ptr(),
                &0b11110000,
                &SimdShuffle::PackBlend8(&raw mut arr as *const u8),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        815,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SimdShufflePackTest_PackBlend8_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShufflePackTest_PackBlend8_Test_test_info_() {
    *SimdShufflePackTest_PackBlend8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_29db_529db);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShufflePackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PackBlend8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    813,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                813,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                813,
            ),
            __Cr_unique_ptr_29db_529db::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SimdShufflePackTest_PackBlend8_Test>>(TestFactoryImpl::<
                        SimdShufflePackTest_PackBlend8_Test,
                    >::internal_new_f4287(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShufflePackTest_PackBlend8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTest_PackBlend4_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTest_PackBlend4_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShufflePackTest_PackBlend4_Test),
    pub delete: unsafe fn(*mut SimdShufflePackTest_PackBlend4_Test),
    pub SetUp: unsafe fn(*mut SimdShufflePackTest_PackBlend4_Test),
    pub TearDown: unsafe fn(*mut SimdShufflePackTest_PackBlend4_Test),
    pub TestBody: unsafe fn(*mut SimdShufflePackTest_PackBlend4_Test),
    pub Setup: unsafe fn(*mut SimdShufflePackTest_PackBlend4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShufflePackTest_PackBlend4_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShufflePackTest_PackBlend4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShufflePackTest_PackBlend4_Test_vtable {
        destroy: SimdShufflePackTest_PackBlend4_Test::dtor,
        delete: |p0| unsafe {
            SimdShufflePackTest_PackBlend4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShufflePackTest_PackBlend4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShufflePackTest_PackBlend4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SimdShufflePackTest_PackBlend4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut arr: [u8; 4] = [0, 2, 4, 6];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0b11110000".as_ptr(),
                c"SimdShuffle::PackBlend4(arr)".as_ptr(),
                &0b11110000,
                &SimdShuffle::PackBlend4(&raw mut arr as *const u8),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        820,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SimdShufflePackTest_PackBlend4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShufflePackTest_PackBlend4_Test_test_info_() {
    *SimdShufflePackTest_PackBlend4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2ff8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShufflePackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PackBlend4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    818,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                818,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                818,
            ),
            unique_ptr_2ff8::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SimdShufflePackTest_PackBlend4_Test>>(TestFactoryImpl::<
                        SimdShufflePackTest_PackBlend4_Test,
                    >::internal_new_76d3d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShufflePackTest_PackBlend4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTest_Pack4Lanes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTest_Pack4Lanes_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShufflePackTest_Pack4Lanes_Test),
    pub delete: unsafe fn(*mut SimdShufflePackTest_Pack4Lanes_Test),
    pub SetUp: unsafe fn(*mut SimdShufflePackTest_Pack4Lanes_Test),
    pub TearDown: unsafe fn(*mut SimdShufflePackTest_Pack4Lanes_Test),
    pub TestBody: unsafe fn(*mut SimdShufflePackTest_Pack4Lanes_Test),
    pub Setup: unsafe fn(*mut SimdShufflePackTest_Pack4Lanes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShufflePackTest_Pack4Lanes_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShufflePackTest_Pack4Lanes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShufflePackTest_Pack4Lanes_Test_vtable {
        destroy: SimdShufflePackTest_Pack4Lanes_Test::dtor,
        delete: |p0| unsafe {
            SimdShufflePackTest_Pack4Lanes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShufflePackTest_Pack4Lanes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShufflePackTest_Pack4Lanes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SimdShufflePackTest_Pack4Lanes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut arr: [u8; 4] = [1, 8, 0xa0, 0x7c];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0x7ca00801".as_ptr(),
                c"SimdShuffle::Pack4Lanes(arr)".as_ptr(),
                &0x7ca00801,
                &SimdShuffle::Pack4Lanes(&raw mut arr as *const u8),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        825,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SimdShufflePackTest_Pack4Lanes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShufflePackTest_Pack4Lanes_Test_test_info_() {
    *SimdShufflePackTest_Pack4Lanes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d18d_553d6404547bd18d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShufflePackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Pack4Lanes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    823,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                823,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                823,
            ),
            __Cr_unique_ptr_d18d_553d6404547bd18d::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SimdShufflePackTest_Pack4Lanes_Test>>(TestFactoryImpl::<
                        SimdShufflePackTest_Pack4Lanes_Test,
                    >::internal_new_956bc(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShufflePackTest_Pack4Lanes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTest_Pack16Lanes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTest_Pack16Lanes_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShufflePackTest_Pack16Lanes_Test),
    pub delete: unsafe fn(*mut SimdShufflePackTest_Pack16Lanes_Test),
    pub SetUp: unsafe fn(*mut SimdShufflePackTest_Pack16Lanes_Test),
    pub TearDown: unsafe fn(*mut SimdShufflePackTest_Pack16Lanes_Test),
    pub TestBody: unsafe fn(*mut SimdShufflePackTest_Pack16Lanes_Test),
    pub Setup: unsafe fn(*mut SimdShufflePackTest_Pack16Lanes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShufflePackTest_Pack16Lanes_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShufflePackTest_Pack16Lanes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShufflePackTest_Pack16Lanes_Test_vtable {
        destroy: SimdShufflePackTest_Pack16Lanes_Test::dtor,
        delete: |p0| unsafe {
            SimdShufflePackTest_Pack16Lanes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShufflePackTest_Pack16Lanes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShufflePackTest_Pack16Lanes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SimdShufflePackTest_Pack16Lanes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut arr: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let mut imms: [u32; 4] = [0, 0, 0, 0];
        SimdShuffle::Pack16Lanes(&raw mut imms as *mut u32, &raw mut arr as *const u8);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_i32_i32_i32_i32>>::call_u32_array(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_i32_i32_i32_i32>>(
                    ElementsAre_i32_i32_i32_i32(0x03020100, 0x07060504, 0x0b0a0908, 0x0f0e0d0c),
                ),
                c"imms".as_ptr(),
                &raw const imms,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        833,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SimdShufflePackTest_Pack16Lanes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShufflePackTest_Pack16Lanes_Test_test_info_() {
    *SimdShufflePackTest_Pack16Lanes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_67f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShufflePackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Pack16Lanes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    828,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                828,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                828,
            ),
            unique_ptr_67f0::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SimdShufflePackTest_Pack16Lanes_Test>>(TestFactoryImpl::<
                        SimdShufflePackTest_Pack16Lanes_Test,
                    >::internal_new_8a978(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShufflePackTest_Pack16Lanes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatchVpshufd_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatchVpshufd_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatchVpshufd_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatchVpshufd_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatchVpshufd_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatchVpshufd_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatchVpshufd_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatchVpshufd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatchVpshufd_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatchVpshufd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatchVpshufd_Test_vtable {
        destroy: SimdShuffleTest_TryMatchVpshufd_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatchVpshufd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatchVpshufd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatchVpshufd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SimdShuffleTest_TryMatchVpshufd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(shuffle32x8, [u8; 8]);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x8Shuffle(
                    &__Cr_array_b7f31::<u8, 32> {
                        __elems_: [
                            12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 28, 29, 30, 31, 24, 25, 26, 27, 20,
                            21, 22, 23, 16, 17, 18, 19,
                        ],
                    },
                    shuffle32x8 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        842,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x8Shuffle( {{12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 28, 29, 30, 31, 24, 25, 26, 27, 20, 21, 22, 23, 16, 17, 18, 19}}, shuffle32x8)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[0]".as_ptr(),
                c"3".as_ptr(),
                &raw const (*shuffle32x8)[0],
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        844,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[1]".as_ptr(),
                c"2".as_ptr(),
                &raw const (*shuffle32x8)[1],
                &2,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        845,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[2]".as_ptr(),
                c"1".as_ptr(),
                &raw const (*shuffle32x8)[2],
                &1,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        846,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[3]".as_ptr(),
                c"0".as_ptr(),
                &raw const (*shuffle32x8)[3],
                &0,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        847,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[4]".as_ptr(),
                c"7".as_ptr(),
                &raw const (*shuffle32x8)[4],
                &7,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        848,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[5]".as_ptr(),
                c"6".as_ptr(),
                &raw const (*shuffle32x8)[5],
                &6,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        849,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[6]".as_ptr(),
                c"5".as_ptr(),
                &raw const (*shuffle32x8)[6],
                &5,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        850,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[7]".as_ptr(),
                c"4".as_ptr(),
                &raw const (*shuffle32x8)[7],
                &4,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        851,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        let mut control: u8 = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchVpshufd(
                    shuffle32x8 as *const u8,
                    &raw mut control,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        854,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchVpshufd(shuffle32x8, &control)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"control".as_ptr(),
                c"0b00'01'10'11".as_ptr(),
                &raw const control,
                &0b00_01_10_11,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        855,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatchVpshufd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatchVpshufd_Test_test_info_() {
    *SimdShuffleTest_TryMatchVpshufd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_78e6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryMatchVpshufd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    837,
                );
                t_2.live()
            },
            GetTypeId_SimdShuffleTest(),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                837,
            ),
            SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                837,
            ),
            unique_ptr_78e6::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatchVpshufd_Test>>(TestFactoryImpl::<
                        SimdShuffleTest_TryMatchVpshufd_Test,
                    >::internal_new_135a1(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTest_TryMatchVpshufd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatchShufps256_Test {
    pub base: SimdShuffleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest_TryMatchShufps256_Test_vtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest_TryMatchShufps256_Test),
    pub delete: unsafe fn(*mut SimdShuffleTest_TryMatchShufps256_Test),
    pub SetUp: unsafe fn(*mut SimdShuffleTest_TryMatchShufps256_Test),
    pub TearDown: unsafe fn(*mut SimdShuffleTest_TryMatchShufps256_Test),
    pub TestBody: unsafe fn(*mut SimdShuffleTest_TryMatchShufps256_Test),
    pub Setup: unsafe fn(*mut SimdShuffleTest_TryMatchShufps256_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdShuffleTest_TryMatchShufps256_Test_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTest_TryMatchShufps256_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTest_TryMatchShufps256_Test_vtable {
        destroy: SimdShuffleTest_TryMatchShufps256_Test::dtor,
        delete: |p0| unsafe {
            SimdShuffleTest_TryMatchShufps256_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimdShuffleTest_TryMatchShufps256_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimdShuffleTest_TryMatchShufps256_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimdShuffleTest::ctor(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SimdShuffleTest_TryMatchShufps256_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(shuffle32x8, [u8; 8]);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatch32x8Shuffle(
                    &__Cr_array_b7f31::<u8, 32> {
                        __elems_: [
                            12, 13, 14, 15, 8, 9, 10, 11, 36, 37, 38, 39, 32, 33, 34, 35, 28, 29, 30, 31, 24, 25, 26,
                            27, 52, 53, 54, 55, 48, 49, 50, 51,
                        ],
                    },
                    shuffle32x8 as *mut u8,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        863,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x8Shuffle( {{12, 13, 14, 15, 8, 9, 10, 11, 36, 37, 38, 39, 32, 33, 34, 35, 28, 29, 30, 31, 24, 25, 26, 27, 52, 53, 54, 55, 48, 49, 50, 51}}, shuffle32x8)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[0]".as_ptr(),
                c"3".as_ptr(),
                &raw const (*shuffle32x8)[0],
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        864,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[1]".as_ptr(),
                c"2".as_ptr(),
                &raw const (*shuffle32x8)[1],
                &2,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        865,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[2]".as_ptr(),
                c"9".as_ptr(),
                &raw const (*shuffle32x8)[2],
                &9,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        866,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[3]".as_ptr(),
                c"8".as_ptr(),
                &raw const (*shuffle32x8)[3],
                &8,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        867,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[4]".as_ptr(),
                c"7".as_ptr(),
                &raw const (*shuffle32x8)[4],
                &7,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        868,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[5]".as_ptr(),
                c"6".as_ptr(),
                &raw const (*shuffle32x8)[5],
                &6,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        869,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[6]".as_ptr(),
                c"13".as_ptr(),
                &raw const (*shuffle32x8)[6],
                &13,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        870,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"shuffle32x8[7]".as_ptr(),
                c"12".as_ptr(),
                &raw const (*shuffle32x8)[7],
                &12,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        871,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        let mut control: u8 = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SimdShuffleTest::TryMatchShufps256(
                    shuffle32x8 as *const u8,
                    &raw mut control,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        874,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchShufps256(shuffle32x8, &control)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"control".as_ptr(),
                c"0b00'01'10'11".as_ptr(),
                &raw const control,
                &0b00_01_10_11,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        875,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
    }
}

pub static SimdShuffleTest_TryMatchShufps256_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SimdShuffleTest_TryMatchShufps256_Test_test_info_() {
    *SimdShuffleTest_TryMatchShufps256_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_c131);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TryMatchShufps256".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        858,
                    );
                    t_2.live()
                },
                GetTypeId_SimdShuffleTest(),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    858,
                ),
                SuiteApiResolver::<SimdShuffleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                    858,
                ),
                unique_ptr_c131::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimdShuffleTest_TryMatchShufps256_Test>>(
                        TestFactoryImpl::<SimdShuffleTest_TryMatchShufps256_Test>::internal_new_015b9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SimdShuffleTest_TryMatchShufps256_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimdShuffleTest::dtor(this as *mut SimdShuffleTest); }
}
