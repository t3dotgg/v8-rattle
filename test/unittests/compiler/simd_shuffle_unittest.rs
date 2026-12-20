// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/simd-shuffle-unittest.cc

use crate::lib::array::array;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{
    UniquePtrSimdShufflePackTestPack16LanesTest, UniquePtrSimdShufflePackTestPack4LanesTest,
    UniquePtrSimdShufflePackTestPackBlend4Test, UniquePtrSimdShufflePackTestPackBlend8Test,
    UniquePtrSimdShufflePackTestPackShuffle4Test, UniquePtrSimdShuffleTestCanonicalHalfSizeMatchersTest,
    UniquePtrSimdShuffleTestCanonicalMatchersTest, UniquePtrSimdShuffleTestCanonicalizeHalfShuffleTest,
    UniquePtrSimdShuffleTestCanonicalizeShuffleTest, UniquePtrSimdShuffleTestPairwiseReduceTest,
    UniquePtrSimdShuffleTestShuffle64x1Test, UniquePtrSimdShuffleTestShuffle64x2Test,
    UniquePtrSimdShuffleTestTryMatch16x1ShuffleTest, UniquePtrSimdShuffleTestTryMatch16x2ShuffleTest,
    UniquePtrSimdShuffleTestTryMatch16x4ShuffleTest, UniquePtrSimdShuffleTestTryMatch16x8ShuffleTest,
    UniquePtrSimdShuffleTestTryMatch32x1ShuffleTest, UniquePtrSimdShuffleTestTryMatch32x2ShuffleTest,
    UniquePtrSimdShuffleTestTryMatch32x4OneLaneSwizzleTest, UniquePtrSimdShuffleTestTryMatch32x4ReverseTest,
    UniquePtrSimdShuffleTestTryMatch32x4ShuffleTest, UniquePtrSimdShuffleTestTryMatch32x8ShuffleTest,
    UniquePtrSimdShuffleTestTryMatchBlendTest, UniquePtrSimdShuffleTestTryMatchConcatTest,
    UniquePtrSimdShuffleTestTryMatchIdentityTest, UniquePtrSimdShuffleTestTryMatchShufps256Test,
    UniquePtrSimdShuffleTestTryMatchSplatTest, UniquePtrSimdShuffleTestTryMatchVpshufdTest,
    UniquePtrSimdShuffleTestUpperToLowerReduceTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::TupleI32I32I32_4;
use crate::lib::utility::{PairCanonicalShuffle16, PairCanonicalShuffle8};
use crate::src::base::macros::arraysize;
use crate::src::compiler::backend::simd_shuffle::{CanonicalShuffle, SimdShuffle};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::elements_are_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_simd_shuffle_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreMatcher, PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher_2,
};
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

/// Helper to make calls to private shuffle functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest {
    pub base: Test,
}

impl SimdShuffleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SIMD_SHUFFLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestShuffle<const SIZE: i32, const N: usize> {
    pub non_canonical: array<u8, N>,
    pub canonical: array<u8, N>,
    pub needs_swap: bool,
    pub is_swizzle: bool,
}

impl SimdShuffleTest {
    /// Call testing members in wasm.
    #[inline]
    pub unsafe fn canonicalize_shuffle(
        inputs_equal: bool,
        shuffle: *mut array<u8, 16>,
        needs_swap: *mut bool,
        is_swizzle: *mut bool,
    ) {
        SimdShuffle::canonicalize_shuffle::<16>(
            inputs_equal,
            array::<u8, 16>::index(shuffle, 0),
            needs_swap,
            is_swizzle,
        );
    }

    #[inline]
    pub unsafe fn canonicalize_half_shuffle(
        inputs_equal: bool,
        shuffle: *mut array<u8, 8>,
        needs_swap: *mut bool,
        is_swizzle: *mut bool,
    ) {
        SimdShuffle::canonicalize_shuffle::<8>(inputs_equal, array::<u8, 8>::index(shuffle, 0), needs_swap, is_swizzle);
    }

    #[inline]
    pub unsafe fn try_match_identity(shuffle: *const array<u8, 16>) -> bool {
        SimdShuffle::try_match_identity(array::<u8, 16>::index_const(shuffle, 0))
    }

    #[inline]
    pub unsafe fn try_match_splat_16(shuffle: *const array<u8, 16>, index: *mut i32) -> bool {
        SimdShuffle::try_match_splat_16(array::<u8, 16>::index_const(shuffle, 0), index)
    }

    #[inline]
    pub unsafe fn try_match_splat<const LANES: i32, const N: usize>(
        shuffle: *const array<u8, 16>,
        index: *mut i32,
    ) -> bool {
        SimdShuffle::try_match_splat::<LANES, N>(array::<u8, 16>::index_const(shuffle, 0), index)
    }

    #[inline]
    pub unsafe fn try_match64x1_shuffle(shuffle: *const array<u8, 16>, shuffle64x1: *mut u8) -> bool {
        SimdShuffle::try_match64x1_shuffle(array::<u8, 16>::index_const(shuffle, 0), shuffle64x1)
    }

    #[inline]
    pub unsafe fn try_match64x2_shuffle(shuffle: *const array<u8, 16>, shuffle64x2: *mut u8) -> bool {
        SimdShuffle::try_match64x2_shuffle(array::<u8, 16>::index_const(shuffle, 0), shuffle64x2)
    }

    #[inline]
    pub unsafe fn try_match32x1_shuffle(shuffle: *const array<u8, 16>, shuffle32x1: *mut u8) -> bool {
        SimdShuffle::try_match32x1_shuffle(array::<u8, 16>::index_const(shuffle, 0), shuffle32x1)
    }

    #[inline]
    pub unsafe fn try_match32x2_shuffle(shuffle: *const array<u8, 16>, shuffle32x2: *mut u8) -> bool {
        SimdShuffle::try_match32x2_shuffle(array::<u8, 16>::index_const(shuffle, 0), shuffle32x2)
    }

    #[inline]
    pub unsafe fn try_match32x4_shuffle(shuffle: *const array<u8, 16>, shuffle32x4: *mut u8) -> bool {
        SimdShuffle::try_match32x4_shuffle(array::<u8, 16>::index_const(shuffle, 0), shuffle32x4)
    }

    #[inline]
    pub unsafe fn try_match32x8_shuffle(shuffle: *const array<u8, 32>, shuffle32x8: *mut u8) -> bool {
        SimdShuffle::try_match32x8_shuffle(array::<u8, 32>::index_const(shuffle, 0), shuffle32x8)
    }

    #[inline]
    pub unsafe fn try_match32x4_reverse(shuffle32x4: *const u8) -> bool {
        SimdShuffle::try_match32x4_reverse(shuffle32x4)
    }

    #[inline]
    pub unsafe fn try_match32x4_one_lane_swizzle(shuffle32x4: *const u8, from: *mut u8, to: *mut u8) -> bool {
        SimdShuffle::try_match32x4_one_lane_swizzle(shuffle32x4, from, to)
    }

    #[inline]
    pub unsafe fn try_match16x1_shuffle(shuffle: *const array<u8, 16>, shuffle16x1: *mut u8) -> bool {
        SimdShuffle::try_match16x1_shuffle(array::<u8, 16>::index_const(shuffle, 0), shuffle16x1)
    }

    #[inline]
    pub unsafe fn try_match16x2_shuffle(shuffle: *const array<u8, 16>, shuffle16x2: *mut u8) -> bool {
        SimdShuffle::try_match16x2_shuffle(array::<u8, 16>::index_const(shuffle, 0), shuffle16x2)
    }

    #[inline]
    pub unsafe fn try_match16x4_shuffle(shuffle: *const array<u8, 16>, shuffle16x4: *mut u8) -> bool {
        SimdShuffle::try_match16x4_shuffle(array::<u8, 16>::index_const(shuffle, 0), shuffle16x4)
    }

    #[inline]
    pub unsafe fn try_match16x8_shuffle(shuffle: *const array<u8, 16>, shuffle16x8: *mut u8) -> bool {
        SimdShuffle::try_match16x8_shuffle(array::<u8, 16>::index_const(shuffle, 0), shuffle16x8)
    }

    #[inline]
    pub unsafe fn try_match_concat(shuffle: *const array<u8, 16>, offset: *mut u8) -> bool {
        SimdShuffle::try_match_concat(array::<u8, 16>::index_const(shuffle, 0), offset)
    }

    #[inline]
    pub unsafe fn try_match_blend(shuffle: *const array<u8, 16>) -> bool {
        SimdShuffle::try_match_blend(array::<u8, 16>::index_const(shuffle, 0))
    }

    #[inline]
    pub unsafe fn try_match_vpshufd(shuffle32x8: *const u8, control: *mut u8) -> bool {
        SimdShuffle::try_match_vpshufd(shuffle32x8, control)
    }

    #[inline]
    pub unsafe fn try_match_shufps256(shuffle32x8: *const u8, control: *mut u8) -> bool {
        SimdShuffle::try_match_shufps256(shuffle32x8, control)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTest),
    pub delete: unsafe fn(*mut SimdShuffleTest),
    pub set_up: unsafe fn(*mut SimdShuffleTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTest),
    pub test_body: unsafe fn(*mut SimdShuffleTest),
    pub setup: unsafe fn(*mut SimdShuffleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_VTABLE: rt::Const<(rt::VTable<SimdShuffleTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestVtable {
        destroy: SimdShuffleTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTest::destroy(p0);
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
pub struct SimdShuffleTestCanonicalizeShuffleTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestCanonicalizeShuffleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inputs_equal = true;
        let needs_swap = true;
        let is_swizzle = true;
        let mut needs_swap_2 = false;
        let mut is_swizzle_2 = false;
        // Test canonicalization driven by input shuffle.
        // Identity is canonical.
        // Non-canonical identity requires a swap.
        // General shuffle, canonical is unchanged.
        // Non-canonical shuffle requires a swap.
        let mut test_shuffles: [TestShuffle<16, 16>; 4] = [
            TestShuffle::<16, 16> {
                non_canonical: array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
                canonical: array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
                needs_swap: !needs_swap,
                is_swizzle,
            },
            TestShuffle::<16, 16> {
                non_canonical: array::<u8, 16> {
                    __elems: [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31],
                },
                canonical: array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
                needs_swap,
                is_swizzle,
            },
            TestShuffle::<16, 16> {
                non_canonical: array::<u8, 16> { __elems: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23] },
                canonical: array::<u8, 16> { __elems: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23] },
                needs_swap: !needs_swap,
                is_swizzle: !is_swizzle,
            },
            TestShuffle::<16, 16> {
                non_canonical: array::<u8, 16> { __elems: [16, 0, 17, 1, 18, 2, 19, 3, 20, 4, 21, 5, 22, 6, 23, 7] },
                canonical: array::<u8, 16> { __elems: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23] },
                needs_swap,
                is_swizzle: !is_swizzle,
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(test_shuffles) {
            let mut shuffle = (*(&raw mut test_shuffles as *mut TestShuffle<16, 16>).add(i)).non_canonical;
            SimdShuffleTest::canonicalize_shuffle(
                !inputs_equal,
                &raw mut shuffle,
                &raw mut needs_swap_2,
                &raw mut is_swizzle_2,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<array<u8, 16>, array<u8, 16>>(
                    &raw mut gtest_ar,
                    c"shuffle".as_ptr(),
                    c"test_shuffles[i].canonical".as_ptr(),
                    &raw const shuffle,
                    &raw const (*(&raw mut test_shuffles as *mut TestShuffle<16, 16>).add(i)).canonical,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            162,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"needs_swap".as_ptr(),
                    c"test_shuffles[i].needs_swap".as_ptr(),
                    &raw const needs_swap_2,
                    &raw const (*(&raw mut test_shuffles as *mut TestShuffle<16, 16>).add(i)).needs_swap,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            163,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"is_swizzle".as_ptr(),
                    c"test_shuffles[i].is_swizzle".as_ptr(),
                    &raw const is_swizzle_2,
                    &raw const (*(&raw mut test_shuffles as *mut TestShuffle<16, 16>).add(i)).is_swizzle,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            164,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 1;
        }
        // Test canonicalization when inputs are equal (explicit swizzle).
        // Identity is canonical.
        // Non-canonical identity requires a swap.
        // Canonicalized to swizzle.
        // Canonicalized to swizzle.
        let mut test_swizzles: [TestShuffle<16, 16>; 4] = [
            TestShuffle::<16, 16> {
                non_canonical: array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
                canonical: array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
                needs_swap: !needs_swap,
                is_swizzle,
            },
            TestShuffle::<16, 16> {
                non_canonical: array::<u8, 16> {
                    __elems: [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31],
                },
                canonical: array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
                needs_swap: !needs_swap,
                is_swizzle,
            },
            TestShuffle::<16, 16> {
                non_canonical: array::<u8, 16> { __elems: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23] },
                canonical: array::<u8, 16> { __elems: [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7] },
                needs_swap: !needs_swap,
                is_swizzle,
            },
            TestShuffle::<16, 16> {
                non_canonical: array::<u8, 16> { __elems: [16, 0, 17, 1, 18, 2, 19, 3, 20, 4, 21, 5, 22, 6, 23, 7] },
                canonical: array::<u8, 16> { __elems: [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7] },
                needs_swap: !needs_swap,
                is_swizzle,
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(test_swizzles) {
            let mut shuffle = (*(&raw mut test_swizzles as *mut TestShuffle<16, 16>).add(i)).non_canonical;
            SimdShuffleTest::canonicalize_shuffle(
                inputs_equal,
                &raw mut shuffle,
                &raw mut needs_swap_2,
                &raw mut is_swizzle_2,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<array<u8, 16>, array<u8, 16>>(
                    &raw mut gtest_ar,
                    c"shuffle".as_ptr(),
                    c"test_swizzles[i].canonical".as_ptr(),
                    &raw const shuffle,
                    &raw const (*(&raw mut test_swizzles as *mut TestShuffle<16, 16>).add(i)).canonical,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            193,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"needs_swap".as_ptr(),
                    c"test_swizzles[i].needs_swap".as_ptr(),
                    &raw const needs_swap_2,
                    &raw const (*(&raw mut test_swizzles as *mut TestShuffle<16, 16>).add(i)).needs_swap,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            194,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"is_swizzle".as_ptr(),
                    c"test_swizzles[i].is_swizzle".as_ptr(),
                    &raw const is_swizzle_2,
                    &raw const (*(&raw mut test_swizzles as *mut TestShuffle<16, 16>).add(i)).is_swizzle,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            195,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestCanonicalizeShuffleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CanonicalizeShuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                128,
            ),
            UniquePtrSimdShuffleTestCanonicalizeShuffleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestCanonicalizeShuffleTest>>(TestFactoryImplVtable::<SimdShuffleTestCanonicalizeShuffleTest>::new_simd_shuffle_test_canonicalize_shuffle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestCanonicalizeShuffleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_CANONICALIZE_SHUFFLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestCanonicalizeShuffleTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestCanonicalizeShuffleTest),
    pub delete: unsafe fn(*mut SimdShuffleTestCanonicalizeShuffleTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestCanonicalizeShuffleTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestCanonicalizeShuffleTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestCanonicalizeShuffleTest),
    pub setup: unsafe fn(*mut SimdShuffleTestCanonicalizeShuffleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_CANONICALIZE_SHUFFLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestCanonicalizeShuffleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestCanonicalizeShuffleTestVtable {
        destroy: SimdShuffleTestCanonicalizeShuffleTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestCanonicalizeShuffleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestCanonicalizeShuffleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestCanonicalizeHalfShuffleTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestCanonicalizeHalfShuffleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inputs_equal = true;
        let needs_swap = true;
        let is_swizzle = true;
        let mut needs_swap_2 = false;
        let mut is_swizzle_2 = false;
        // Test canonicalization driven by input shuffle.
        // Identity is canonical.
        // Non-canonical identity requires a swap.
        // General shuffle, canonical is unchanged.
        // Non-canonical shuffle requires a swap.
        let mut test_shuffles: [TestShuffle<8, 8>; 4] = [
            TestShuffle::<8, 8> {
                non_canonical: array::<u8, 8> { __elems: [0, 1, 2, 3, 4, 5, 6, 7] },
                canonical: array::<u8, 8> { __elems: [0, 1, 2, 3, 4, 5, 6, 7] },
                needs_swap: !needs_swap,
                is_swizzle,
            },
            TestShuffle::<8, 8> {
                non_canonical: array::<u8, 8> { __elems: [16, 17, 18, 19, 20, 21, 22, 23] },
                canonical: array::<u8, 8> { __elems: [0, 1, 2, 3, 4, 5, 6, 7] },
                needs_swap,
                is_swizzle,
            },
            TestShuffle::<8, 8> {
                non_canonical: array::<u8, 8> { __elems: [0, 16, 1, 17, 2, 18, 3, 19] },
                canonical: array::<u8, 8> { __elems: [0, 16, 1, 17, 2, 18, 3, 19] },
                needs_swap: !needs_swap,
                is_swizzle: !is_swizzle,
            },
            TestShuffle::<8, 8> {
                non_canonical: array::<u8, 8> { __elems: [16, 0, 17, 1, 18, 2, 19, 3] },
                canonical: array::<u8, 8> { __elems: [0, 16, 1, 17, 2, 18, 3, 19] },
                needs_swap,
                is_swizzle: !is_swizzle,
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(test_shuffles) {
            let mut shuffle = (*(&raw mut test_shuffles as *mut TestShuffle<8, 8>).add(i)).non_canonical;
            SimdShuffleTest::canonicalize_half_shuffle(
                !inputs_equal,
                &raw mut shuffle,
                &raw mut needs_swap_2,
                &raw mut is_swizzle_2,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<array<u8, 8>, array<u8, 8>>(
                    &raw mut gtest_ar,
                    c"shuffle".as_ptr(),
                    c"test_shuffles[i].canonical".as_ptr(),
                    &raw const shuffle,
                    &raw const (*(&raw mut test_shuffles as *mut TestShuffle<8, 8>).add(i)).canonical,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            233,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"needs_swap".as_ptr(),
                    c"test_shuffles[i].needs_swap".as_ptr(),
                    &raw const needs_swap_2,
                    &raw const (*(&raw mut test_shuffles as *mut TestShuffle<8, 8>).add(i)).needs_swap,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            234,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"is_swizzle".as_ptr(),
                    c"test_shuffles[i].is_swizzle".as_ptr(),
                    &raw const is_swizzle_2,
                    &raw const (*(&raw mut test_shuffles as *mut TestShuffle<8, 8>).add(i)).is_swizzle,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            235,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 1;
        }
        // Test canonicalization when inputs are equal (explicit swizzle).
        // Identity is canonical.
        // Second-lane identity masks down to [0..7].
        // Interleaved 8x8 swizzle.
        // Interleaved 8x8 swizzle, starting from src1.
        // Interleaved 8x8 swizzle, starting from upper half of src0.
        // Interleaved 8x8 swizzle, starting from upper half of src1.
        let mut test_swizzles: [TestShuffle<8, 8>; 6] = [
            TestShuffle::<8, 8> {
                non_canonical: array::<u8, 8> { __elems: [0, 1, 2, 3, 4, 5, 6, 7] },
                canonical: array::<u8, 8> { __elems: [0, 1, 2, 3, 4, 5, 6, 7] },
                needs_swap: !needs_swap,
                is_swizzle,
            },
            TestShuffle::<8, 8> {
                non_canonical: array::<u8, 8> { __elems: [16, 17, 18, 19, 20, 21, 22, 23] },
                canonical: array::<u8, 8> { __elems: [0, 1, 2, 3, 4, 5, 6, 7] },
                needs_swap: !needs_swap,
                is_swizzle,
            },
            TestShuffle::<8, 8> {
                non_canonical: array::<u8, 8> { __elems: [0, 16, 1, 17, 2, 18, 3, 19] },
                canonical: array::<u8, 8> { __elems: [0, 0, 1, 1, 2, 2, 3, 3] },
                needs_swap: !needs_swap,
                is_swizzle,
            },
            TestShuffle::<8, 8> {
                non_canonical: array::<u8, 8> { __elems: [16, 0, 17, 1, 18, 2, 19, 3] },
                canonical: array::<u8, 8> { __elems: [0, 0, 1, 1, 2, 2, 3, 3] },
                needs_swap: !needs_swap,
                is_swizzle,
            },
            TestShuffle::<8, 8> {
                non_canonical: array::<u8, 8> { __elems: [4, 20, 5, 21, 6, 22, 7, 23] },
                canonical: array::<u8, 8> { __elems: [4, 4, 5, 5, 6, 6, 7, 7] },
                needs_swap: !needs_swap,
                is_swizzle,
            },
            TestShuffle::<8, 8> {
                non_canonical: array::<u8, 8> { __elems: [20, 4, 21, 5, 22, 6, 23, 7] },
                canonical: array::<u8, 8> { __elems: [4, 4, 5, 5, 6, 6, 7, 7] },
                needs_swap: !needs_swap,
                is_swizzle,
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(test_swizzles) {
            let mut shuffle = (*(&raw mut test_swizzles as *mut TestShuffle<8, 8>).add(i)).non_canonical;
            SimdShuffleTest::canonicalize_half_shuffle(
                inputs_equal,
                &raw mut shuffle,
                &raw mut needs_swap_2,
                &raw mut is_swizzle_2,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<array<u8, 8>, array<u8, 8>>(
                    &raw mut gtest_ar,
                    c"shuffle".as_ptr(),
                    c"test_swizzles[i].canonical".as_ptr(),
                    &raw const shuffle,
                    &raw const (*(&raw mut test_swizzles as *mut TestShuffle<8, 8>).add(i)).canonical,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            274,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"needs_swap".as_ptr(),
                    c"test_swizzles[i].needs_swap".as_ptr(),
                    &raw const needs_swap_2,
                    &raw const (*(&raw mut test_swizzles as *mut TestShuffle<8, 8>).add(i)).needs_swap,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            275,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"is_swizzle".as_ptr(),
                    c"test_swizzles[i].is_swizzle".as_ptr(),
                    &raw const is_swizzle_2,
                    &raw const (*(&raw mut test_swizzles as *mut TestShuffle<8, 8>).add(i)).is_swizzle,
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            276,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 1;
        }
    }
}

pub static SIMD_SHUFFLE_TEST_CANONICALIZE_HALF_SHUFFLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_canonicalize_half_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_CANONICALIZE_HALF_SHUFFLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestCanonicalizeHalfShuffleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CanonicalizeHalfShuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                199,
            ),
            UniquePtrSimdShuffleTestCanonicalizeHalfShuffleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestCanonicalizeHalfShuffleTest>>(TestFactoryImplVtable::<SimdShuffleTestCanonicalizeHalfShuffleTest>::new_simd_shuffle_test_canonicalize_half_shuffle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestCanonicalizeHalfShuffleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_CANONICALIZE_HALF_SHUFFLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestCanonicalizeHalfShuffleTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestCanonicalizeHalfShuffleTest),
    pub delete: unsafe fn(*mut SimdShuffleTestCanonicalizeHalfShuffleTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestCanonicalizeHalfShuffleTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestCanonicalizeHalfShuffleTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestCanonicalizeHalfShuffleTest),
    pub setup: unsafe fn(*mut SimdShuffleTestCanonicalizeHalfShuffleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_CANONICALIZE_HALF_SHUFFLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestCanonicalizeHalfShuffleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestCanonicalizeHalfShuffleTestVtable {
        destroy: SimdShuffleTestCanonicalizeHalfShuffleTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestCanonicalizeHalfShuffleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestCanonicalizeHalfShuffleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatchIdentityTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatchIdentityTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Match shuffle that returns first source operand.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_identity(
                        &array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] }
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        283,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchIdentity( {{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15}})".as_ptr(),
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
        // The non-canonicalized identity shuffle doesn't match.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_identity(
                        &array::<u8, 16> { __elems: [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31] }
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        286,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatchIdentity( {{16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31}})".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Even one lane out of place is not an identity shuffle.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_identity(
                        &array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 31] }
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        289,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchIdentity( {{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 31}})".as_ptr(),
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

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_IDENTITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match_identity_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH_IDENTITY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatchIdentityTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatchIdentity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                280,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                280,
            ),
            UniquePtrSimdShuffleTestTryMatchIdentityTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatchIdentityTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatchIdentityTest>::new_simd_shuffle_test_try_match_identity_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatchIdentityTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH_IDENTITY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatchIdentityTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatchIdentityTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatchIdentityTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatchIdentityTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatchIdentityTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatchIdentityTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatchIdentityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_IDENTITY_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatchIdentityTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatchIdentityTestVtable {
        destroy: SimdShuffleTestTryMatchIdentityTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatchIdentityTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatchIdentityTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatchSplatTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatchSplatTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut index: i32 = 0;
        // All lanes from the same 32 bit source lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_splat::<4, 4>(
                        &array::<u8, 16> { __elems: [4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7] },
                        &raw mut index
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        296,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchSplat<4>( {{4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7}}, &index)"
                                    .as_ptr(),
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
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"1".as_ptr(), c"index".as_ptr(), &1, &raw const index);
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        297,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // It shouldn't match for other vector shapes.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_splat::<8, 2>(
                        &array::<u8, 16> { __elems: [4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7] },
                        &raw mut index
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        300,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchSplat<8>( {{4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7}}, &index)"
                                    .as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_splat_16(
                        &array::<u8, 16> { __elems: [4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7] },
                        &raw mut index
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        302,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchSplat<16>( {{4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7}}, &index)"
                                    .as_ptr(),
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
        // All lanes from the same 16 bit source lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_splat::<8, 2>(
                        &array::<u8, 16> { __elems: [16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17] },
                        &raw mut index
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        306,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatchSplat<8>( {{16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17}}, &index)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"8".as_ptr(), c"index".as_ptr(), &8, &raw const index);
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // It shouldn't match for other vector shapes.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_splat::<4, 4>(
                        &array::<u8, 16> { __elems: [16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17] },
                        &raw mut index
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        311,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatchSplat<4>( {{16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17}}, &index)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_splat_16(
                        &array::<u8, 16> { __elems: [16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17] },
                        &raw mut index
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        314,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatchSplat<16>( {{16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17}}, &index)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // All lanes from the same 8 bit source lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_splat_16(
                        &array::<u8, 16> { __elems: [7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7] },
                        &raw mut index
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        317,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchSplat<16>( {{7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7}}, &index)"
                                    .as_ptr(),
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
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"7".as_ptr(), c"index".as_ptr(), &7, &raw const index);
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // It shouldn't match for other vector shapes.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_splat::<4, 4>(
                        &array::<u8, 16> { __elems: [7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7] },
                        &raw mut index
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        321,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchSplat<4>( {{7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7}}, &index)"
                                    .as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_splat::<8, 2>(
                        &array::<u8, 16> { __elems: [7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7] },
                        &raw mut index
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        323,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchSplat<8>( {{7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7}}, &index)"
                                    .as_ptr(),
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

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_SPLAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match_splat_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH_SPLAT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatchSplatTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatchSplat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                292,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                292,
            ),
            UniquePtrSimdShuffleTestTryMatchSplatTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatchSplatTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatchSplatTest>::new_simd_shuffle_test_try_match_splat_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatchSplatTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SIMD_SHUFFLE_TEST_TRY_MATCH_SPLAT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatchSplatTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatchSplatTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatchSplatTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatchSplatTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatchSplatTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatchSplatTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatchSplatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_SPLAT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatchSplatTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatchSplatTestVtable {
        destroy: SimdShuffleTestTryMatchSplatTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatchSplatTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatchSplatTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatchConcatTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatchConcatTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut offset: u8 = 0;
        // Ascending indices, jump at end to same input (concatenating swizzle).
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_concat(
                        &array::<u8, 16> { __elems: [3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2] },
                        &raw mut offset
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchConcat( {{3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2}}, &offset)"
                                    .as_ptr(),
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
            EqHelper::compare::<i32, u8>(&raw mut gtest_ar, c"3".as_ptr(), c"offset".as_ptr(), &3, &raw const offset);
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        331,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Ascending indices, jump at end to other input (concatenating shuffle).
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_concat(
                        &array::<u8, 16> { __elems: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19] },
                        &raw mut offset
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        334,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatchConcat( {{4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19}}, &offset)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(&raw mut gtest_ar, c"4".as_ptr(), c"offset".as_ptr(), &4, &raw const offset);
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Shuffles that should not match:
        // Ascending indices, but jump isn't at end/beginning.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_concat(
                        &array::<u8, 16> { __elems: [3, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6] },
                        &raw mut offset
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        340,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchConcat( {{3, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6}}, &offset)"
                                    .as_ptr(),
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
        // Ascending indices, but multiple jumps.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_concat(
                        &array::<u8, 16> { __elems: [0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3] },
                        &raw mut offset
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        343,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchConcat( {{0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3}}, &offset)"
                                    .as_ptr(),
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

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_CONCAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match_concat_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH_CONCAT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatchConcatTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatchConcat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                326,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                326,
            ),
            UniquePtrSimdShuffleTestTryMatchConcatTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatchConcatTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatchConcatTest>::new_simd_shuffle_test_try_match_concat_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatchConcatTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH_CONCAT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatchConcatTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatchConcatTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatchConcatTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatchConcatTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatchConcatTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatchConcatTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatchConcatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_CONCAT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatchConcatTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatchConcatTestVtable {
        destroy: SimdShuffleTestTryMatchConcatTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatchConcatTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatchConcatTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch32x1ShuffleTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatch32x1ShuffleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut shuffle32x1: u8 = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x1_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 14, 15, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle32x1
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        348,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x1Shuffle({{12, 13, 14, 15}}, &shuffle32x1)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x1".as_ptr(),
                &3,
                &raw const shuffle32x1,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        349,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x1_shuffle(
                        &array::<u8, 16> { __elems: [16, 17, 18, 19, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle32x1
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x1Shuffle({{16, 17, 18, 19}}, &shuffle32x1)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle32x1".as_ptr(),
                &4,
                &raw const shuffle32x1,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        351,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x1_shuffle(
                        &array::<u8, 16> { __elems: [3, 4, 5, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle32x1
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        353,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x1Shuffle({{3, 4, 5, 6}}, &shuffle32x1)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x1_shuffle(
                        &array::<u8, 16> { __elems: [19, 18, 17, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle32x1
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        354,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x1Shuffle({{19, 18, 17, 16}}, &shuffle32x1)".as_ptr(),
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

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X1_SHUFFLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match32x1_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH32X1_SHUFFLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatch32x1ShuffleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatch32x1Shuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                346,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                346,
            ),
            UniquePtrSimdShuffleTestTryMatch32x1ShuffleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatch32x1ShuffleTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatch32x1ShuffleTest>::new_simd_shuffle_test_try_match32x1_shuffle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatch32x1ShuffleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH32X1_SHUFFLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch32x1ShuffleTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatch32x1ShuffleTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatch32x1ShuffleTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatch32x1ShuffleTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatch32x1ShuffleTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatch32x1ShuffleTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatch32x1ShuffleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X1_SHUFFLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatch32x1ShuffleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatch32x1ShuffleTestVtable {
        destroy: SimdShuffleTestTryMatch32x1ShuffleTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatch32x1ShuffleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatch32x1ShuffleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch32x2ShuffleTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatch32x2ShuffleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut shuffle32x2 = rt::room!([u8; 2]);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x2_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 14, 15, 8, 9, 10, 11, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle32x2 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        360,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x2Shuffle({{12, 13, 14, 15, 8, 9, 10, 11}}, shuffle32x2)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x2[0]".as_ptr(),
                &3,
                &raw const shuffle32x2[0],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle32x2[1]".as_ptr(),
                &2,
                &raw const shuffle32x2[1],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        362,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x2_shuffle(
                        &array::<u8, 16> { __elems: [4, 5, 6, 7, 16, 17, 18, 19, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle32x2 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        364,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x2Shuffle({{4, 5, 6, 7, 16, 17, 18, 19}}, shuffle32x2)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle32x2[0]".as_ptr(),
                &1,
                &raw const shuffle32x2[0],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        365,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle32x2[1]".as_ptr(),
                &4,
                &raw const shuffle32x2[1],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        366,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x2_shuffle(
                        &array::<u8, 16> { __elems: [3, 4, 5, 6, 16, 17, 18, 19, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle32x2 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        369,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x2Shuffle({{3, 4, 5, 6, 16, 17, 18, 19}}, shuffle32x2)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x2_shuffle(
                        &array::<u8, 16> { __elems: [4, 5, 6, 7, 19, 18, 17, 16, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle32x2 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        372,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x2Shuffle({{4, 5, 6, 7, 19, 18, 17, 16}}, shuffle32x2)".as_ptr(),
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

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X2_SHUFFLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match32x2_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH32X2_SHUFFLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatch32x2ShuffleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatch32x2Shuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                357,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                357,
            ),
            UniquePtrSimdShuffleTestTryMatch32x2ShuffleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatch32x2ShuffleTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatch32x2ShuffleTest>::new_simd_shuffle_test_try_match32x2_shuffle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatch32x2ShuffleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH32X2_SHUFFLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch32x2ShuffleTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatch32x2ShuffleTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatch32x2ShuffleTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatch32x2ShuffleTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatch32x2ShuffleTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatch32x2ShuffleTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatch32x2ShuffleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X2_SHUFFLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatch32x2ShuffleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatch32x2ShuffleTestVtable {
        destroy: SimdShuffleTestTryMatch32x2ShuffleTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatch32x2ShuffleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatch32x2ShuffleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch32x4ShuffleTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatch32x4ShuffleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut shuffle32x4 = rt::room!([u8; 4]);
        // Match if each group of 4 bytes is from the same 32 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x4_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19] },
                        &raw mut shuffle32x4 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        380,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x4Shuffle( {{12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19}}, shuffle32x4)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x4[0]".as_ptr(),
                &3,
                &raw const shuffle32x4[0],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        381,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle32x4[1]".as_ptr(),
                &2,
                &raw const shuffle32x4[1],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle32x4[2]".as_ptr(),
                &1,
                &raw const shuffle32x4[2],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle32x4[3]".as_ptr(),
                &4,
                &raw const shuffle32x4[3],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        384,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Bytes must be in order in the 32 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x4_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 14, 14, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19] },
                        &raw mut shuffle32x4 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        388,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x4Shuffle( {{12, 13, 14, 14, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19}}, shuffle32x4)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Each group must start with the first byte in the 32 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x4_shuffle(
                        &array::<u8, 16> { __elems: [13, 14, 15, 12, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19] },
                        &raw mut shuffle32x4 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        392,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x4Shuffle( {{13, 14, 15, 12, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19}}, shuffle32x4)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X4_SHUFFLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match32x4_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH32X4_SHUFFLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatch32x4ShuffleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatch32x4Shuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                375,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                375,
            ),
            UniquePtrSimdShuffleTestTryMatch32x4ShuffleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatch32x4ShuffleTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatch32x4ShuffleTest>::new_simd_shuffle_test_try_match32x4_shuffle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatch32x4ShuffleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH32X4_SHUFFLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch32x4ShuffleTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatch32x4ShuffleTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatch32x4ShuffleTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatch32x4ShuffleTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatch32x4ShuffleTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatch32x4ShuffleTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatch32x4ShuffleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X4_SHUFFLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatch32x4ShuffleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatch32x4ShuffleTestVtable {
        destroy: SimdShuffleTestTryMatch32x4ShuffleTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatch32x4ShuffleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatch32x4ShuffleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch32x8ShuffleTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatch32x8ShuffleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(shuffle32x8, [u8; 8]);
        // Match if each group of 4 bytes is from the same 32 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x8_shuffle(
                        &array::<u8, 32> {
                            __elems: [
                                12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
                                27, 28, 29, 30, 31, 0, 1, 2, 3
                            ]
                        },
                        shuffle32x8 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        401,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x8Shuffle( {{12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 0, 1, 2, 3}}, shuffle32x8)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x8[0]".as_ptr(),
                &3,
                &raw const (*shuffle32x8)[0],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle32x8[1]".as_ptr(),
                &2,
                &raw const (*shuffle32x8)[1],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        403,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle32x8[2]".as_ptr(),
                &1,
                &raw const (*shuffle32x8)[2],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle32x8[3]".as_ptr(),
                &4,
                &raw const (*shuffle32x8)[3],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        405,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"shuffle32x8[4]".as_ptr(),
                &5,
                &raw const (*shuffle32x8)[4],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        406,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"shuffle32x8[5]".as_ptr(),
                &6,
                &raw const (*shuffle32x8)[5],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        407,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"7".as_ptr(),
                c"shuffle32x8[6]".as_ptr(),
                &7,
                &raw const (*shuffle32x8)[6],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        408,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"shuffle32x8[7]".as_ptr(),
                &0,
                &raw const (*shuffle32x8)[7],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        409,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Bytes must be in order in the 32 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x8_shuffle(
                        &array::<u8, 32> {
                            __elems: [
                                12, 13, 14, 14, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
                                27, 28, 29, 30, 31, 0, 1, 2, 3
                            ]
                        },
                        shuffle32x8 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        414,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x8Shuffle( {{12, 13, 14, 14, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 0, 1, 2, 3}}, shuffle32x8)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Each group must start with the first byte in the 32 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x8_shuffle(
                        &array::<u8, 32> {
                            __elems: [
                                13, 14, 15, 12, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
                                27, 28, 29, 30, 31, 0, 1, 2, 3
                            ]
                        },
                        shuffle32x8 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        419,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x8Shuffle( {{13, 14, 15, 12, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 0, 1, 2, 3}}, shuffle32x8)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X8_SHUFFLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match32x8_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH32X8_SHUFFLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatch32x8ShuffleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatch32x8Shuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                395,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                395,
            ),
            UniquePtrSimdShuffleTestTryMatch32x8ShuffleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatch32x8ShuffleTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatch32x8ShuffleTest>::new_simd_shuffle_test_try_match32x8_shuffle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatch32x8ShuffleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH32X8_SHUFFLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch32x8ShuffleTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatch32x8ShuffleTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatch32x8ShuffleTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatch32x8ShuffleTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatch32x8ShuffleTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatch32x8ShuffleTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatch32x8ShuffleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X8_SHUFFLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatch32x8ShuffleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatch32x8ShuffleTestVtable {
        destroy: SimdShuffleTestTryMatch32x8ShuffleTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatch32x8ShuffleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatch32x8ShuffleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch32x4ReverseTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatch32x4ReverseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let low_rev = array::<u8, 16> { __elems: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3] };
        let mut shuffle32x4 = rt::room!(array<u8, 4>);
        // low
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x4_shuffle(
                        &raw const low_rev,
                        array::<u8, 4>::data(&raw mut shuffle32x4)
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        427,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Shuffle(low_rev, shuffle32x4.data())".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x4[0]".as_ptr(),
                &3,
                array::<u8, 4>::index(&raw mut shuffle32x4, 0),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        428,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle32x4[1]".as_ptr(),
                &2,
                array::<u8, 4>::index(&raw mut shuffle32x4, 1),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        429,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle32x4[2]".as_ptr(),
                &1,
                array::<u8, 4>::index(&raw mut shuffle32x4, 2),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        430,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"shuffle32x4[3]".as_ptr(),
                &0,
                array::<u8, 4>::index(&raw mut shuffle32x4, 3),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        431,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x4_reverse(
                        array::<u8, 4>::data(&raw mut shuffle32x4)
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        432,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Reverse(shuffle32x4.data())".as_ptr(),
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
            EqHelper::compare::<CanonicalShuffle, CanonicalShuffle>(
                &raw mut gtest_ar,
                c"SimdShuffle::TryMatchCanonical(low_rev)".as_ptr(),
                c"SimdShuffle::CanonicalShuffle::kS32x4Reverse".as_ptr(),
                &SimdShuffle::try_match_canonical(&raw const low_rev),
                &CanonicalShuffle::S32x4Reverse,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        434,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // high
        let mut high_rev =
            array::<u8, 16> { __elems: [28, 29, 30, 31, 24, 25, 26, 27, 20, 21, 22, 23, 16, 17, 18, 19] };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x4_shuffle(
                        &raw const high_rev,
                        array::<u8, 4>::data(&raw mut shuffle32x4)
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        439,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Shuffle(high_rev, shuffle32x4.data())".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"7".as_ptr(),
                c"shuffle32x4[0]".as_ptr(),
                &7,
                array::<u8, 4>::index(&raw mut shuffle32x4, 0),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        440,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"shuffle32x4[1]".as_ptr(),
                &6,
                array::<u8, 4>::index(&raw mut shuffle32x4, 1),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        441,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"shuffle32x4[2]".as_ptr(),
                &5,
                array::<u8, 4>::index(&raw mut shuffle32x4, 2),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        442,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle32x4[3]".as_ptr(),
                &4,
                array::<u8, 4>::index(&raw mut shuffle32x4, 3),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut needs_swap = false;
        let mut is_swizzle = false;
        SimdShuffleTest::canonicalize_shuffle(false, &raw mut high_rev, &raw mut needs_swap, &raw mut is_swizzle);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(needs_swap),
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        448,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"needs_swap".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_swizzle),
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        449,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"is_swizzle".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x4_shuffle(
                        &raw const high_rev,
                        array::<u8, 4>::data(&raw mut shuffle32x4)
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        450,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Shuffle(high_rev, shuffle32x4.data())".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x4_reverse(
                        array::<u8, 4>::data(&raw mut shuffle32x4)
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        451,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Reverse(shuffle32x4.data())".as_ptr(),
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
            EqHelper::compare::<CanonicalShuffle, CanonicalShuffle>(
                &raw mut gtest_ar,
                c"SimdShuffle::TryMatchCanonical(high_rev)".as_ptr(),
                c"SimdShuffle::CanonicalShuffle::kS32x4Reverse".as_ptr(),
                &SimdShuffle::try_match_canonical(&raw const high_rev),
                &CanonicalShuffle::S32x4Reverse,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X4_REVERSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match32x4_reverse_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH32X4_REVERSE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatch32x4ReverseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatch32x4Reverse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                422,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                422,
            ),
            UniquePtrSimdShuffleTestTryMatch32x4ReverseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatch32x4ReverseTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatch32x4ReverseTest>::new_simd_shuffle_test_try_match32x4_reverse_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatch32x4ReverseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH32X4_REVERSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch32x4ReverseTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatch32x4ReverseTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatch32x4ReverseTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatch32x4ReverseTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatch32x4ReverseTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatch32x4ReverseTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatch32x4ReverseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X4_REVERSE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatch32x4ReverseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatch32x4ReverseTestVtable {
        destroy: SimdShuffleTestTryMatch32x4ReverseTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatch32x4ReverseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatch32x4ReverseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch32x4OneLaneSwizzleTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatch32x4OneLaneSwizzleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut shuffle32x4 = rt::room!([u8; 4]);
        let mut from: u8 = 0;
        let mut to: u8 = 0;
        // low
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x4_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
                        &raw mut shuffle32x4 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        463,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x4Shuffle( {{12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15}}, shuffle32x4)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x4[0]".as_ptr(),
                &3,
                &raw const shuffle32x4[0],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        464,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle32x4[1]".as_ptr(),
                &1,
                &raw const shuffle32x4[1],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        465,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle32x4[2]".as_ptr(),
                &2,
                &raw const shuffle32x4[2],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        466,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle32x4[3]".as_ptr(),
                &3,
                &raw const shuffle32x4[3],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        467,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x4_one_lane_swizzle(
                        &raw mut shuffle32x4 as *const u8,
                        &raw mut from,
                        &raw mut to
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        468,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4OneLaneSwizzle(shuffle32x4, &from, &to)".as_ptr(),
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
            EqHelper::compare::<u8, i32>(&raw mut gtest_ar, c"from".as_ptr(), c"3".as_ptr(), &raw const from, &3);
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        469,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(&raw mut gtest_ar, c"to".as_ptr(), c"0".as_ptr(), &raw const to, &0);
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        470,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // high
        let mut high_one =
            array::<u8, 16> { __elems: [16, 17, 18, 19, 20, 21, 22, 23, 20, 21, 22, 23, 28, 29, 30, 31] };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x4_shuffle(
                        &raw const high_one,
                        &raw mut shuffle32x4 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        475,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Shuffle(high_one, shuffle32x4)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle32x4[0]".as_ptr(),
                &4,
                &raw const shuffle32x4[0],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        476,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"shuffle32x4[1]".as_ptr(),
                &5,
                &raw const shuffle32x4[1],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"shuffle32x4[2]".as_ptr(),
                &5,
                &raw const shuffle32x4[2],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        478,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"7".as_ptr(),
                c"shuffle32x4[3]".as_ptr(),
                &7,
                &raw const shuffle32x4[3],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        479,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut needs_swap = false;
        let mut is_swizzle = false;
        SimdShuffleTest::canonicalize_shuffle(false, &raw mut high_one, &raw mut needs_swap, &raw mut is_swizzle);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(needs_swap),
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        484,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"needs_swap".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_swizzle),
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        485,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"is_swizzle".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x4_shuffle(
                        &raw const high_one,
                        &raw mut shuffle32x4 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        486,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4Shuffle(high_one, shuffle32x4)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x4_one_lane_swizzle(
                        &raw mut shuffle32x4 as *const u8,
                        &raw mut from,
                        &raw mut to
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        487,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch32x4OneLaneSwizzle(shuffle32x4, &from, &to)".as_ptr(),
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
            EqHelper::compare::<u8, i32>(&raw mut gtest_ar, c"from".as_ptr(), c"1".as_ptr(), &raw const from, &1);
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        488,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(&raw mut gtest_ar, c"to".as_ptr(), c"2".as_ptr(), &raw const to, &2);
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        489,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X4_ONE_LANE_SWIZZLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match32x4_one_lane_swizzle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH32X4_ONE_LANE_SWIZZLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatch32x4OneLaneSwizzleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatch32x4OneLaneSwizzle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                456,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                456,
            ),
            UniquePtrSimdShuffleTestTryMatch32x4OneLaneSwizzleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatch32x4OneLaneSwizzleTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatch32x4OneLaneSwizzleTest>::new_simd_shuffle_test_try_match32x4_one_lane_swizzle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatch32x4OneLaneSwizzleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH32X4_ONE_LANE_SWIZZLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch32x4OneLaneSwizzleTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatch32x4OneLaneSwizzleTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatch32x4OneLaneSwizzleTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatch32x4OneLaneSwizzleTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatch32x4OneLaneSwizzleTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatch32x4OneLaneSwizzleTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatch32x4OneLaneSwizzleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X4_ONE_LANE_SWIZZLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatch32x4OneLaneSwizzleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatch32x4OneLaneSwizzleTestVtable {
        destroy: SimdShuffleTestTryMatch32x4OneLaneSwizzleTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatch32x4OneLaneSwizzleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatch32x4OneLaneSwizzleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch16x1ShuffleTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatch16x1ShuffleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut shuffle16x1: u8 = 0;
        // Match if each group of 2 bytes is from the same 16 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x1_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x1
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        495,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x1Shuffle({{12, 13}}, &shuffle16x1)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"shuffle16x1".as_ptr(),
                &6,
                &raw const shuffle16x1,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        496,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x1_shuffle(
                        &array::<u8, 16> { __elems: [26, 27, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x1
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        497,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x1Shuffle({{26, 27}}, &shuffle16x1)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"13".as_ptr(),
                c"shuffle16x1".as_ptr(),
                &13,
                &raw const shuffle16x1,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        498,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Bytes must be in order in the 16 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x1_shuffle(
                        &array::<u8, 16> { __elems: [1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x1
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        501,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x1Shuffle({{1, 2}}, &shuffle16x1)".as_ptr(),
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
        // Each group must start with the first byte in the 16 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x1_shuffle(
                        &array::<u8, 16> { __elems: [25, 26, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x1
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        503,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x1Shuffle({{25, 26}}, &shuffle16x1)".as_ptr(),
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

pub static SIMD_SHUFFLE_TEST_TRY_MATCH16X1_SHUFFLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match16x1_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH16X1_SHUFFLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatch16x1ShuffleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatch16x1Shuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                492,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                492,
            ),
            UniquePtrSimdShuffleTestTryMatch16x1ShuffleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatch16x1ShuffleTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatch16x1ShuffleTest>::new_simd_shuffle_test_try_match16x1_shuffle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatch16x1ShuffleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH16X1_SHUFFLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch16x1ShuffleTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatch16x1ShuffleTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatch16x1ShuffleTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatch16x1ShuffleTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatch16x1ShuffleTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatch16x1ShuffleTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatch16x1ShuffleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH16X1_SHUFFLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatch16x1ShuffleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatch16x1ShuffleTestVtable {
        destroy: SimdShuffleTestTryMatch16x1ShuffleTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatch16x1ShuffleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatch16x1ShuffleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch16x2ShuffleTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatch16x2ShuffleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut shuffle16x2 = rt::room!([u8; 2]);
        // Match if each group of 2 bytes is from the same 16 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x2_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 30, 31, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x2 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        509,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x2Shuffle({{12, 13, 30, 31}}, shuffle16x2)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"shuffle16x2[0]".as_ptr(),
                &6,
                &raw const shuffle16x2[0],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        510,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"15".as_ptr(),
                c"shuffle16x2[1]".as_ptr(),
                &15,
                &raw const shuffle16x2[1],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        511,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x2_shuffle(
                        &array::<u8, 16> { __elems: [8, 9, 26, 27, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x2 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        512,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x2Shuffle({{8, 9, 26, 27}}, shuffle16x2)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle16x2[0]".as_ptr(),
                &4,
                &raw const shuffle16x2[0],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        513,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"13".as_ptr(),
                c"shuffle16x2[1]".as_ptr(),
                &13,
                &raw const shuffle16x2[1],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        514,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x2_shuffle(
                        &array::<u8, 16> { __elems: [4, 5, 22, 23, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x2 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        516,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x2Shuffle({{4, 5, 22, 23}}, shuffle16x2)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle16x2[0]".as_ptr(),
                &2,
                &raw const shuffle16x2[0],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        517,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"11".as_ptr(),
                c"shuffle16x2[1]".as_ptr(),
                &11,
                &raw const shuffle16x2[1],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        518,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x2_shuffle(
                        &array::<u8, 16> { __elems: [16, 17, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x2 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        519,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x2Shuffle({{16, 17, 2, 3}}, shuffle16x2)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"shuffle16x2[0]".as_ptr(),
                &8,
                &raw const shuffle16x2[0],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        520,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle16x2[1]".as_ptr(),
                &1,
                &raw const shuffle16x2[1],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        521,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Bytes must be in order in the 16 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x2_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 11, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x2 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        524,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x2Shuffle({{12, 13, 11, 11}}, shuffle16x2)".as_ptr(),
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
        // Each group must start with the first byte in the 16 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x2_shuffle(
                        &array::<u8, 16> { __elems: [1, 0, 3, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x2 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        526,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x2Shuffle({{1, 0, 3, 2}}, shuffle16x2)".as_ptr(),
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

pub static SIMD_SHUFFLE_TEST_TRY_MATCH16X2_SHUFFLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match16x2_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH16X2_SHUFFLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatch16x2ShuffleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatch16x2Shuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                506,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                506,
            ),
            UniquePtrSimdShuffleTestTryMatch16x2ShuffleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatch16x2ShuffleTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatch16x2ShuffleTest>::new_simd_shuffle_test_try_match16x2_shuffle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatch16x2ShuffleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH16X2_SHUFFLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch16x2ShuffleTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatch16x2ShuffleTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatch16x2ShuffleTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatch16x2ShuffleTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatch16x2ShuffleTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatch16x2ShuffleTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatch16x2ShuffleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH16X2_SHUFFLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatch16x2ShuffleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatch16x2ShuffleTestVtable {
        destroy: SimdShuffleTestTryMatch16x2ShuffleTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatch16x2ShuffleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatch16x2ShuffleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch16x4ShuffleTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatch16x4ShuffleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut shuffle16x4 = rt::room!([u8; 4]);
        // Match if each group of 2 bytes is from the same 16 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x4_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 30, 31, 8, 9, 26, 27, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x4 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        533,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x4Shuffle({{12, 13, 30, 31, 8, 9, 26, 27}}, shuffle16x4)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"shuffle16x4[0]".as_ptr(),
                &6,
                &raw const shuffle16x4[0],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        534,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"15".as_ptr(),
                c"shuffle16x4[1]".as_ptr(),
                &15,
                &raw const shuffle16x4[1],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        535,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle16x4[2]".as_ptr(),
                &4,
                &raw const shuffle16x4[2],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        536,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"13".as_ptr(),
                c"shuffle16x4[3]".as_ptr(),
                &13,
                &raw const shuffle16x4[3],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        537,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x4_shuffle(
                        &array::<u8, 16> { __elems: [4, 5, 22, 23, 16, 17, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x4 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        539,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x4Shuffle({{4, 5, 22, 23, 16, 17, 2, 3}}, shuffle16x4)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle16x4[0]".as_ptr(),
                &2,
                &raw const shuffle16x4[0],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        540,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"11".as_ptr(),
                c"shuffle16x4[1]".as_ptr(),
                &11,
                &raw const shuffle16x4[1],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        541,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"shuffle16x4[2]".as_ptr(),
                &8,
                &raw const shuffle16x4[2],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        542,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle16x4[3]".as_ptr(),
                &1,
                &raw const shuffle16x4[3],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        543,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Bytes must be in order in the 16 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x4_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 30, 30, 8, 9, 26, 27, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x4 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        547,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x4Shuffle({{12, 13, 30, 30, 8, 9, 26, 27}}, shuffle16x4)".as_ptr(),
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
        // Each group must start with the first byte in the 16 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x4_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 31, 30, 8, 9, 26, 27, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle16x4 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        550,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch16x4Shuffle({{12, 13, 31, 30, 8, 9, 26, 27}}, shuffle16x4)".as_ptr(),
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

pub static SIMD_SHUFFLE_TEST_TRY_MATCH16X4_SHUFFLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match16x4_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH16X4_SHUFFLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatch16x4ShuffleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatch16x4Shuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                529,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                529,
            ),
            UniquePtrSimdShuffleTestTryMatch16x4ShuffleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatch16x4ShuffleTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatch16x4ShuffleTest>::new_simd_shuffle_test_try_match16x4_shuffle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatch16x4ShuffleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH16X4_SHUFFLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch16x4ShuffleTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatch16x4ShuffleTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatch16x4ShuffleTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatch16x4ShuffleTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatch16x4ShuffleTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatch16x4ShuffleTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatch16x4ShuffleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH16X4_SHUFFLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatch16x4ShuffleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatch16x4ShuffleTestVtable {
        destroy: SimdShuffleTestTryMatch16x4ShuffleTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatch16x4ShuffleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatch16x4ShuffleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch16x8ShuffleTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatch16x8ShuffleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(shuffle16x8, [u8; 8]);
        // Match if each group of 2 bytes is from the same 16 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x8_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 30, 31, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3] },
                        shuffle16x8 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        558,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatch16x8Shuffle( {{12, 13, 30, 31, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3}}, shuffle16x8)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"shuffle16x8[0]".as_ptr(),
                &6,
                &raw const (*shuffle16x8)[0],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        559,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"15".as_ptr(),
                c"shuffle16x8[1]".as_ptr(),
                &15,
                &raw const (*shuffle16x8)[1],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        560,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"shuffle16x8[2]".as_ptr(),
                &4,
                &raw const (*shuffle16x8)[2],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        561,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"13".as_ptr(),
                c"shuffle16x8[3]".as_ptr(),
                &13,
                &raw const (*shuffle16x8)[3],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        562,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"shuffle16x8[4]".as_ptr(),
                &2,
                &raw const (*shuffle16x8)[4],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        563,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"11".as_ptr(),
                c"shuffle16x8[5]".as_ptr(),
                &11,
                &raw const (*shuffle16x8)[5],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        564,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"shuffle16x8[6]".as_ptr(),
                &8,
                &raw const (*shuffle16x8)[6],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        565,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle16x8[7]".as_ptr(),
                &1,
                &raw const (*shuffle16x8)[7],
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        566,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Bytes must be in order in the 16 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x8_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 30, 30, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3] },
                        shuffle16x8 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        570,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatch16x8Shuffle( {{12, 13, 30, 30, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3}}, shuffle16x8)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Each group must start with the first byte in the 16 bit lane.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match16x8_shuffle(
                        &array::<u8, 16> { __elems: [12, 13, 31, 30, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3] },
                        shuffle16x8 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        574,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatch16x8Shuffle( {{12, 13, 31, 30, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3}}, shuffle16x8)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH16X8_SHUFFLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match16x8_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH16X8_SHUFFLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatch16x8ShuffleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatch16x8Shuffle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                553,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                553,
            ),
            UniquePtrSimdShuffleTestTryMatch16x8ShuffleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatch16x8ShuffleTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatch16x8ShuffleTest>::new_simd_shuffle_test_try_match16x8_shuffle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatch16x8ShuffleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH16X8_SHUFFLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatch16x8ShuffleTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatch16x8ShuffleTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatch16x8ShuffleTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatch16x8ShuffleTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatch16x8ShuffleTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatch16x8ShuffleTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatch16x8ShuffleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH16X8_SHUFFLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatch16x8ShuffleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatch16x8ShuffleTestVtable {
        destroy: SimdShuffleTestTryMatch16x8ShuffleTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatch16x8ShuffleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatch16x8ShuffleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatchBlendTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatchBlendTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Match if each byte remains in place.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_blend(&array::<u8, 16> {
                        __elems: [0, 17, 2, 19, 4, 21, 6, 23, 8, 25, 10, 27, 12, 29, 14, 31]
                    })),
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        580,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchBlend( {{0, 17, 2, 19, 4, 21, 6, 23, 8, 25, 10, 27, 12, 29, 14, 31}})"
                                    .as_ptr(),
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
        // Identity is a blend.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_blend(&array::<u8, 16> {
                        __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
                    })),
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        583,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchBlend({{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15}})".as_ptr(),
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
        // Even one lane out of place is not a blend.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_blend(&array::<u8, 16> {
                        __elems: [1, 17, 2, 19, 4, 21, 6, 23, 8, 25, 10, 27, 12, 29, 14, 31]
                    })),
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        586,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchBlend( {{1, 17, 2, 19, 4, 21, 6, 23, 8, 25, 10, 27, 12, 29, 14, 31}})"
                                    .as_ptr(),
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

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_BLEND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match_blend_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH_BLEND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatchBlendTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatchBlend".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                577,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                577,
            ),
            UniquePtrSimdShuffleTestTryMatchBlendTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatchBlendTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatchBlendTest>::new_simd_shuffle_test_try_match_blend_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatchBlendTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SIMD_SHUFFLE_TEST_TRY_MATCH_BLEND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatchBlendTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatchBlendTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatchBlendTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatchBlendTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatchBlendTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatchBlendTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatchBlendTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_BLEND_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatchBlendTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatchBlendTestVtable {
        destroy: SimdShuffleTestTryMatchBlendTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatchBlendTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatchBlendTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestPairwiseReduceTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestPairwiseReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut shuffle64x2 = rt::room!([u8; 2]);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match64x2_shuffle(
                        &array::<u8, 16> { __elems: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7] },
                        &raw mut shuffle64x2 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        592,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatch64x2Shuffle( {{8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7}}, shuffle64x2)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                    assertion_result: AssertionResult::from_bool(SimdShuffle::try_match64x2_reduce(
                        &raw mut shuffle64x2 as *const u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        593,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch64x2Reduce(shuffle64x2)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SimdShuffle::try_match32x4_pairwise_reduce(
                        PAIRWISE_32X4.p() as *const u8,
                        PAIRWISE_32X2.p() as *const u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        600,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch32x4PairwiseReduce(pairwise_32x4, pairwise_32x2)".as_ptr(),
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

pub static SIMD_SHUFFLE_TEST_PAIRWISE_REDUCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_pairwise_reduce_test_test_info() {
    *SIMD_SHUFFLE_TEST_PAIRWISE_REDUCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestPairwiseReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PairwiseReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                589,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                589,
            ),
            UniquePtrSimdShuffleTestPairwiseReduceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestPairwiseReduceTest>>(TestFactoryImplVtable::<SimdShuffleTestPairwiseReduceTest>::new_simd_shuffle_test_pairwise_reduce_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static PAIRWISE_32X4: rt::Const<[u8; 16]> = rt::Const::new([4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 0, 1, 2, 3]);

pub static PAIRWISE_32X2: rt::Const<[u8; 16]> = rt::Const::new([8, 9, 10, 11, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3]);

impl SimdShuffleTestPairwiseReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SIMD_SHUFFLE_TEST_PAIRWISE_REDUCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestPairwiseReduceTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestPairwiseReduceTest),
    pub delete: unsafe fn(*mut SimdShuffleTestPairwiseReduceTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestPairwiseReduceTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestPairwiseReduceTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestPairwiseReduceTest),
    pub setup: unsafe fn(*mut SimdShuffleTestPairwiseReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_PAIRWISE_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestPairwiseReduceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestPairwiseReduceTestVtable {
        destroy: SimdShuffleTestPairwiseReduceTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestPairwiseReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestPairwiseReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestUpperToLowerReduceTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestUpperToLowerReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffle::try_match32x4_upper_to_lower_reduce(
                        UPPER_TO_LOWER_32X4.p() as *const u8,
                        UPPER_TO_LOWER_32X2.p() as *const u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        609,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"SimdShuffle::TryMatch32x4UpperToLowerReduce(upper_to_lower_32x4, upper_to_lower_32x2)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                    assertion_result: AssertionResult::from_bool(SimdShuffle::try_match16x8_upper_to_lower_reduce(
                        UPPER_TO_LOWER_16X8.p() as *const u8,
                        UPPER_TO_LOWER_16X4.p() as *const u8,
                        UPPER_TO_LOWER_16X2.p() as *const u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        618,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"SimdShuffle::TryMatch16x8UpperToLowerReduce( upper_to_lower_16x8, upper_to_lower_16x4, upper_to_lower_16x2)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                    assertion_result: AssertionResult::from_bool(SimdShuffle::try_match8x16_upper_to_lower_reduce(
                        UPPER_TO_LOWER_8X16.p() as *const u8,
                        UPPER_TO_LOWER_8X8.p() as *const u8,
                        UPPER_TO_LOWER_8X4.p() as *const u8,
                        UPPER_TO_LOWER_8X2.p() as *const u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        630,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"SimdShuffle::TryMatch8x16UpperToLowerReduce( upper_to_lower_8x16, upper_to_lower_8x8, upper_to_lower_8x4, upper_to_lower_8x2)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_TEST_UPPER_TO_LOWER_REDUCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_upper_to_lower_reduce_test_test_info() {
    *SIMD_SHUFFLE_TEST_UPPER_TO_LOWER_REDUCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestUpperToLowerReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UpperToLowerReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                603,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                603,
            ),
            UniquePtrSimdShuffleTestUpperToLowerReduceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestUpperToLowerReduceTest>>(TestFactoryImplVtable::<SimdShuffleTestUpperToLowerReduceTest>::new_simd_shuffle_test_upper_to_lower_reduce_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static UPPER_TO_LOWER_32X4: rt::Const<[u8; 16]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 0, 1, 2, 3]);

pub static UPPER_TO_LOWER_32X2: rt::Const<[u8; 16]> = rt::Const::new([4, 5, 6, 7, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3]);

pub static UPPER_TO_LOWER_16X8: rt::Const<[u8; 17]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 0, 1, 0, 1, 0, 1, 0]);

pub static UPPER_TO_LOWER_16X4: rt::Const<[u8; 16]> = rt::Const::new([4, 5, 6, 7, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1]);

pub static UPPER_TO_LOWER_16X2: rt::Const<[u8; 16]> = rt::Const::new([2, 3, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1]);

pub static UPPER_TO_LOWER_8X16: rt::Const<[u8; 17]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 0, 1, 0, 1, 0, 1, 0]);

pub static UPPER_TO_LOWER_8X8: rt::Const<[u8; 16]> = rt::Const::new([4, 5, 6, 7, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1]);

pub static UPPER_TO_LOWER_8X4: rt::Const<[u8; 16]> = rt::Const::new([2, 3, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1]);

pub static UPPER_TO_LOWER_8X2: rt::Const<[u8; 16]> = rt::Const::new([1, 0, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1]);

impl SimdShuffleTestUpperToLowerReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_UPPER_TO_LOWER_REDUCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestUpperToLowerReduceTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestUpperToLowerReduceTest),
    pub delete: unsafe fn(*mut SimdShuffleTestUpperToLowerReduceTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestUpperToLowerReduceTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestUpperToLowerReduceTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestUpperToLowerReduceTest),
    pub setup: unsafe fn(*mut SimdShuffleTestUpperToLowerReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_UPPER_TO_LOWER_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestUpperToLowerReduceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestUpperToLowerReduceTestVtable {
        destroy: SimdShuffleTestUpperToLowerReduceTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestUpperToLowerReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestUpperToLowerReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestShuffle64x1Test {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestShuffle64x1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut shuffle64x1: u8 = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match64x1_shuffle(
                        &array::<u8, 16> { __elems: [24, 25, 26, 27, 28, 29, 30, 31, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle64x1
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        636,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch64x1Shuffle({{24, 25, 26, 27, 28, 29, 30, 31}}, &shuffle64x1)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"shuffle64x1".as_ptr(),
                &3,
                &raw const shuffle64x1,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        637,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match64x1_shuffle(
                        &array::<u8, 16> { __elems: [8, 9, 10, 11, 12, 13, 14, 15, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle64x1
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        639,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch64x1Shuffle({{8, 9, 10, 11, 12, 13, 14, 15}}, &shuffle64x1)".as_ptr(),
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
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"shuffle64x1".as_ptr(),
                &1,
                &raw const shuffle64x1,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        640,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match64x1_shuffle(
                        &array::<u8, 16> { __elems: [1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 0, 0, 0, 0, 0, 0] },
                        &raw mut shuffle64x1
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        642,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatch64x1Shuffle({{1, 2, 3, 4, 5, 6, 7, 8}}, &shuffle64x1)".as_ptr(),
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

pub static SIMD_SHUFFLE_TEST_SHUFFLE64X1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_shuffle64x1_test_test_info() {
    *SIMD_SHUFFLE_TEST_SHUFFLE64X1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestShuffle64x1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Shuffle64x1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                633,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                633,
            ),
            UniquePtrSimdShuffleTestShuffle64x1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestShuffle64x1Test>>(
                    TestFactoryImplVtable::<SimdShuffleTestShuffle64x1Test>::new_simd_shuffle_test_shuffle64x1_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestShuffle64x1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SIMD_SHUFFLE_TEST_SHUFFLE64X1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestShuffle64x1TestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestShuffle64x1Test),
    pub delete: unsafe fn(*mut SimdShuffleTestShuffle64x1Test),
    pub set_up: unsafe fn(*mut SimdShuffleTestShuffle64x1Test),
    pub tear_down: unsafe fn(*mut SimdShuffleTestShuffle64x1Test),
    pub test_body: unsafe fn(*mut SimdShuffleTestShuffle64x1Test),
    pub setup: unsafe fn(*mut SimdShuffleTestShuffle64x1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_SHUFFLE64X1_TEST_VTABLE: rt::Const<(rt::VTable<SimdShuffleTestShuffle64x1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimdShuffleTestShuffle64x1TestVtable {
            destroy: SimdShuffleTestShuffle64x1Test::destroy,
            delete: |p0| unsafe {
                SimdShuffleTestShuffle64x1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimdShuffleTestShuffle64x1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestShuffle64x2Test {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestShuffle64x2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(shuffle64x2, array<u8, 8>);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffle::try_match64x2_shuffle(
                        IDENTITY_64X2.p() as *const u8,
                        array::<u8, 8>::data(shuffle64x2)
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        650,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch64x2Shuffle(identity_64x2, shuffle64x2.data())".as_ptr(),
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
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle64x2[0]".as_ptr(),
                c"0".as_ptr(),
                array::<u8, 8>::index(shuffle64x2, 0),
                &0,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        651,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle64x2[1]".as_ptr(),
                c"1".as_ptr(),
                array::<u8, 8>::index(shuffle64x2, 1),
                &1,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        652,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffle::try_match64x2_shuffle(
                        SHUFFLE_1_3.p() as *const u8,
                        array::<u8, 8>::data(shuffle64x2)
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        657,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch64x2Shuffle(shuffle_1_3, shuffle64x2.data())".as_ptr(),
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
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle64x2[0]".as_ptr(),
                c"1".as_ptr(),
                array::<u8, 8>::index(shuffle64x2, 0),
                &1,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        658,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle64x2[1]".as_ptr(),
                c"3".as_ptr(),
                array::<u8, 8>::index(shuffle64x2, 1),
                &3,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        659,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffle::try_match64x2_shuffle(
                        REV_64X2.p() as *const u8,
                        array::<u8, 8>::data(shuffle64x2)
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        663,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch64x2Shuffle(rev_64x2, shuffle64x2.data())".as_ptr(),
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
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle64x2[0]".as_ptr(),
                c"1".as_ptr(),
                array::<u8, 8>::index(shuffle64x2, 0),
                &1,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        664,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle64x2[1]".as_ptr(),
                c"0".as_ptr(),
                array::<u8, 8>::index(shuffle64x2, 1),
                &0,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        665,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffle::try_match64x2_shuffle(
                        DUP0_64X2.p() as *const u8,
                        array::<u8, 8>::data(shuffle64x2)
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        669,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch64x2Shuffle(dup0_64x2, shuffle64x2.data())".as_ptr(),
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
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle64x2[0]".as_ptr(),
                c"0".as_ptr(),
                array::<u8, 8>::index(shuffle64x2, 0),
                &0,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        670,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle64x2[1]".as_ptr(),
                c"0".as_ptr(),
                array::<u8, 8>::index(shuffle64x2, 1),
                &0,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        671,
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
                    assertion_result: AssertionResult::from_bool(SimdShuffle::try_match64x2_shuffle(
                        DUP1_64X2.p() as *const u8,
                        array::<u8, 8>::data(shuffle64x2)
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        675,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SimdShuffle::TryMatch64x2Shuffle(dup1_64x2, shuffle64x2.data())".as_ptr(),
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
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle64x2[0]".as_ptr(),
                c"1".as_ptr(),
                array::<u8, 8>::index(shuffle64x2, 0),
                &1,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        676,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle64x2[1]".as_ptr(),
                c"1".as_ptr(),
                array::<u8, 8>::index(shuffle64x2, 1),
                &1,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        677,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_TEST_SHUFFLE64X2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_shuffle64x2_test_test_info() {
    *SIMD_SHUFFLE_TEST_SHUFFLE64X2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestShuffle64x2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Shuffle64x2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                645,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                645,
            ),
            UniquePtrSimdShuffleTestShuffle64x2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestShuffle64x2Test>>(
                    TestFactoryImplVtable::<SimdShuffleTestShuffle64x2Test>::new_simd_shuffle_test_shuffle64x2_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static IDENTITY_64X2: rt::Const<[u8; 16]> = rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);

pub static SHUFFLE_1_3: rt::Const<[u8; 16]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 28, 29, 30, 31]);

pub static REV_64X2: rt::Const<[u8; 16]> = rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7]);

pub static DUP0_64X2: rt::Const<[u8; 16]> = rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7]);

pub static DUP1_64X2: rt::Const<[u8; 16]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 8, 9, 10, 11, 12, 13, 14, 15]);

impl SimdShuffleTestShuffle64x2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr = &raw const SIMD_SHUFFLE_TEST_SHUFFLE64X2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestShuffle64x2TestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestShuffle64x2Test),
    pub delete: unsafe fn(*mut SimdShuffleTestShuffle64x2Test),
    pub set_up: unsafe fn(*mut SimdShuffleTestShuffle64x2Test),
    pub tear_down: unsafe fn(*mut SimdShuffleTestShuffle64x2Test),
    pub test_body: unsafe fn(*mut SimdShuffleTestShuffle64x2Test),
    pub setup: unsafe fn(*mut SimdShuffleTestShuffle64x2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_SHUFFLE64X2_TEST_VTABLE: rt::Const<(rt::VTable<SimdShuffleTestShuffle64x2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimdShuffleTestShuffle64x2TestVtable {
            destroy: SimdShuffleTestShuffle64x2Test::destroy,
            delete: |p0| unsafe {
                SimdShuffleTestShuffle64x2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimdShuffleTestShuffle64x2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestCanonicalMatchersTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestCanonicalMatchersTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut begin = array::<PairCanonicalShuffle16, 31>::begin_const(TEST_SHUFFLES.p());
        let end = array::<PairCanonicalShuffle16, 31>::end_const(TEST_SHUFFLES.p());
        while !eq_wrap_iter_wrap_iter::<PairCanonicalShuffle16>(begin, end) {
            let parts = begin.deref();
            let canonical = &raw const (*parts).first;
            let shuffle = &raw const (*parts).second;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<CanonicalShuffle, CanonicalShuffle>(
                    &raw mut gtest_ar,
                    c"canonical".as_ptr(),
                    c"SimdShuffle::TryMatchCanonical(shuffle)".as_ptr(),
                    canonical,
                    &SimdShuffle::try_match_canonical(shuffle),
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            750,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            __wrap_iter::<*const PairCanonicalShuffle16>::inc(&raw mut begin);
        }
    }
}

pub static SIMD_SHUFFLE_TEST_CANONICAL_MATCHERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_canonical_matchers_test_test_info() {
    *SIMD_SHUFFLE_TEST_CANONICAL_MATCHERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestCanonicalMatchersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CanonicalMatchers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                680,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                680,
            ),
            UniquePtrSimdShuffleTestCanonicalMatchersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestCanonicalMatchersTest>>(TestFactoryImplVtable::<SimdShuffleTestCanonicalMatchersTest>::new_simd_shuffle_test_canonical_matchers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_SHUFFLES: rt::Const<array<PairCanonicalShuffle16, 31>> =
    rt::Const::new(array::<PairCanonicalShuffle16, 31> {
        __elems: [
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::Identity,
                second: array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::Unknown,
                second: array::<u8, 16> { __elems: [0, 1, 2, 3, 16, 17, 18, 19, 16, 17, 18, 19, 20, 21, 22, 23] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S64x2ReverseBytes,
                second: array::<u8, 16> { __elems: [7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10, 9, 8] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S64x2Reverse,
                second: array::<u8, 16> { __elems: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S64x2Even,
                second: array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S64x2Odd,
                second: array::<u8, 16> { __elems: [8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 28, 29, 30, 31] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S32x4ReverseBytes,
                second: array::<u8, 16> { __elems: [3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S32x4Reverse,
                second: array::<u8, 16> { __elems: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S32x4InterleaveLowHalves,
                second: array::<u8, 16> { __elems: [0, 1, 2, 3, 16, 17, 18, 19, 4, 5, 6, 7, 20, 21, 22, 23] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S32x4InterleaveHighHalves,
                second: array::<u8, 16> { __elems: [8, 9, 10, 11, 24, 25, 26, 27, 12, 13, 14, 15, 28, 29, 30, 31] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S32x4Even,
                second: array::<u8, 16> { __elems: [0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S32x4Odd,
                second: array::<u8, 16> { __elems: [4, 5, 6, 7, 12, 13, 14, 15, 20, 21, 22, 23, 28, 29, 30, 31] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S32x4TransposeEven,
                second: array::<u8, 16> { __elems: [0, 1, 2, 3, 16, 17, 18, 19, 8, 9, 10, 11, 24, 25, 26, 27] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S32x4TransposeOdd,
                second: array::<u8, 16> { __elems: [4, 5, 6, 7, 20, 21, 22, 23, 12, 13, 14, 15, 28, 29, 30, 31] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S16x8ReverseBytes,
                second: array::<u8, 16> { __elems: [1, 0, 3, 2, 5, 4, 7, 6, 9, 8, 11, 10, 13, 12, 15, 14] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S16x8InterleaveLowHalves,
                second: array::<u8, 16> { __elems: [0, 1, 16, 17, 2, 3, 18, 19, 4, 5, 20, 21, 6, 7, 22, 23] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S16x8InterleaveHighHalves,
                second: array::<u8, 16> { __elems: [8, 9, 24, 25, 10, 11, 26, 27, 12, 13, 28, 29, 14, 15, 30, 31] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S16x8Even,
                second: array::<u8, 16> { __elems: [0, 1, 4, 5, 8, 9, 12, 13, 16, 17, 20, 21, 24, 25, 28, 29] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S16x8Odd,
                second: array::<u8, 16> { __elems: [2, 3, 6, 7, 10, 11, 14, 15, 18, 19, 22, 23, 26, 27, 30, 31] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S16x8TransposeEven,
                second: array::<u8, 16> { __elems: [0, 1, 16, 17, 4, 5, 20, 21, 8, 9, 24, 25, 12, 13, 28, 29] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S16x8TransposeOdd,
                second: array::<u8, 16> { __elems: [2, 3, 18, 19, 6, 7, 22, 23, 10, 11, 26, 27, 14, 15, 30, 31] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S16x8TopBottomInterleave,
                second: array::<u8, 16> { __elems: [0, 1, 8, 9, 2, 3, 10, 11, 4, 5, 12, 13, 6, 7, 14, 15] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S8x16InterleaveLowHalves,
                second: array::<u8, 16> { __elems: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S8x16InterleaveHighHalves,
                second: array::<u8, 16> { __elems: [8, 24, 9, 25, 10, 26, 11, 27, 12, 28, 13, 29, 14, 30, 15, 31] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S8x16Even,
                second: array::<u8, 16> { __elems: [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S8x16Odd,
                second: array::<u8, 16> { __elems: [1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S8x16TransposeEven,
                second: array::<u8, 16> { __elems: [0, 16, 2, 18, 4, 20, 6, 22, 8, 24, 10, 26, 12, 28, 14, 30] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S8x16TransposeOdd,
                second: array::<u8, 16> { __elems: [1, 17, 3, 19, 5, 21, 7, 23, 9, 25, 11, 27, 13, 29, 15, 31] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S32x2Reverse,
                second: array::<u8, 16> { __elems: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S16x4Reverse,
                second: array::<u8, 16> { __elems: [6, 7, 4, 5, 2, 3, 0, 1, 14, 15, 12, 13, 10, 11, 8, 9] },
            },
            PairCanonicalShuffle16 {
                first: CanonicalShuffle::S16x2Reverse,
                second: array::<u8, 16> { __elems: [2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13] },
            },
        ],
    });

impl SimdShuffleTestCanonicalMatchersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_CANONICAL_MATCHERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestCanonicalMatchersTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestCanonicalMatchersTest),
    pub delete: unsafe fn(*mut SimdShuffleTestCanonicalMatchersTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestCanonicalMatchersTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestCanonicalMatchersTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestCanonicalMatchersTest),
    pub setup: unsafe fn(*mut SimdShuffleTestCanonicalMatchersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_CANONICAL_MATCHERS_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestCanonicalMatchersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestCanonicalMatchersTestVtable {
        destroy: SimdShuffleTestCanonicalMatchersTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestCanonicalMatchersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestCanonicalMatchersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestCanonicalHalfSizeMatchersTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestCanonicalHalfSizeMatchersTest {
    pub unsafe fn test_body(this: *mut Self) {
        for pair in rt::each(
            array::<PairCanonicalShuffle8, 34>::begin_const(TEST_HALF_SHUFFLES.p()).__i,
            array::<PairCanonicalShuffle8, 34>::end_const(TEST_HALF_SHUFFLES.p()).__i,
        ) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<CanonicalShuffle, CanonicalShuffle>(
                    &raw mut gtest_ar,
                    c"pair.first".as_ptr(),
                    c"SimdShuffle::TryMatchCanonical(pair.second)".as_ptr(),
                    &raw const (*pair).first,
                    &SimdShuffle::try_match_canonical_2(&raw const (*pair).second),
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
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            804,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_TEST_CANONICAL_HALF_SIZE_MATCHERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_canonical_half_size_matchers_test_test_info() {
    *SIMD_SHUFFLE_TEST_CANONICAL_HALF_SIZE_MATCHERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestCanonicalHalfSizeMatchersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CanonicalHalfSizeMatchers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                754,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                754,
            ),
            UniquePtrSimdShuffleTestCanonicalHalfSizeMatchersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestCanonicalHalfSizeMatchersTest>>(TestFactoryImplVtable::<SimdShuffleTestCanonicalHalfSizeMatchersTest>::new_simd_shuffle_test_canonical_half_size_matchers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_HALF_SHUFFLES: rt::Const<array<PairCanonicalShuffle8, 34>> =
    rt::Const::new(array::<PairCanonicalShuffle8, 34> {
        __elems: [
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::Identity,
                second: array::<u8, 8> { __elems: [0, 1, 2, 3, 4, 5, 6, 7] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::Unknown,
                second: array::<u8, 8> { __elems: [24, 25, 26, 27, 28, 29, 30, 31] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::Unknown,
                second: array::<u8, 8> { __elems: [0, 3, 16, 17, 19, 16, 21, 23] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S64x2Odd,
                second: array::<u8, 8> { __elems: [8, 9, 10, 11, 12, 13, 14, 15] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S64x2ReverseBytes,
                second: array::<u8, 8> { __elems: [7, 6, 5, 4, 3, 2, 1, 0] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S32x4Even,
                second: array::<u8, 8> { __elems: [0, 1, 2, 3, 8, 9, 10, 11] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S32x4Odd,
                second: array::<u8, 8> { __elems: [4, 5, 6, 7, 12, 13, 14, 15] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S32x4InterleaveLowHalves,
                second: array::<u8, 8> { __elems: [0, 1, 2, 3, 16, 17, 18, 19] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S32x4InterleaveHighHalves,
                second: array::<u8, 8> { __elems: [8, 9, 10, 11, 24, 25, 26, 27] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S32x4TransposeOdd,
                second: array::<u8, 8> { __elems: [4, 5, 6, 7, 20, 21, 22, 23] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S32x4ReverseBytes,
                second: array::<u8, 8> { __elems: [3, 2, 1, 0, 7, 6, 5, 4] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S32x4Reverse,
                second: array::<u8, 8> { __elems: [12, 13, 14, 15, 8, 9, 10, 11] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S32x2Reverse,
                second: array::<u8, 8> { __elems: [4, 5, 6, 7, 0, 1, 2, 3] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S16x4Even,
                second: array::<u8, 8> { __elems: [0, 1, 4, 5, 16, 17, 20, 21] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S16x4Odd,
                second: array::<u8, 8> { __elems: [2, 3, 6, 7, 18, 19, 22, 23] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S16x8Even,
                second: array::<u8, 8> { __elems: [0, 1, 4, 5, 8, 9, 12, 13] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S16x8Odd,
                second: array::<u8, 8> { __elems: [2, 3, 6, 7, 10, 11, 14, 15] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S16x8InterleaveLowHalves,
                second: array::<u8, 8> { __elems: [0, 1, 16, 17, 2, 3, 18, 19] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S16x8InterleaveHighHalves,
                second: array::<u8, 8> { __elems: [8, 9, 24, 25, 10, 11, 26, 27] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S16x4InterleaveHighHalves,
                second: array::<u8, 8> { __elems: [4, 5, 20, 21, 6, 7, 22, 23] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S16x8TransposeEven,
                second: array::<u8, 8> { __elems: [0, 1, 16, 17, 4, 5, 20, 21] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S16x8TransposeOdd,
                second: array::<u8, 8> { __elems: [2, 3, 18, 19, 6, 7, 22, 23] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S16x8ReverseBytes,
                second: array::<u8, 8> { __elems: [1, 0, 3, 2, 5, 4, 7, 6] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S16x4Reverse,
                second: array::<u8, 8> { __elems: [6, 7, 4, 5, 2, 3, 0, 1] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S16x2Reverse,
                second: array::<u8, 8> { __elems: [2, 3, 0, 1, 6, 7, 4, 5] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S8x8Even,
                second: array::<u8, 8> { __elems: [0, 2, 4, 6, 16, 18, 20, 22] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S8x8Odd,
                second: array::<u8, 8> { __elems: [1, 3, 5, 7, 17, 19, 21, 23] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S8x16Even,
                second: array::<u8, 8> { __elems: [0, 2, 4, 6, 8, 10, 12, 14] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S8x16Odd,
                second: array::<u8, 8> { __elems: [1, 3, 5, 7, 9, 11, 13, 15] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S8x16InterleaveLowHalves,
                second: array::<u8, 8> { __elems: [0, 16, 1, 17, 2, 18, 3, 19] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S8x16InterleaveHighHalves,
                second: array::<u8, 8> { __elems: [8, 24, 9, 25, 10, 26, 11, 27] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S8x8InterleaveHighHalves,
                second: array::<u8, 8> { __elems: [4, 20, 5, 21, 6, 22, 7, 23] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S8x16TransposeEven,
                second: array::<u8, 8> { __elems: [0, 16, 2, 18, 4, 20, 6, 22] },
            },
            PairCanonicalShuffle8 {
                first: CanonicalShuffle::S8x16TransposeOdd,
                second: array::<u8, 8> { __elems: [1, 17, 3, 19, 5, 21, 7, 23] },
            },
        ],
    });

impl SimdShuffleTestCanonicalHalfSizeMatchersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_CANONICAL_HALF_SIZE_MATCHERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestCanonicalHalfSizeMatchersTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestCanonicalHalfSizeMatchersTest),
    pub delete: unsafe fn(*mut SimdShuffleTestCanonicalHalfSizeMatchersTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestCanonicalHalfSizeMatchersTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestCanonicalHalfSizeMatchersTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestCanonicalHalfSizeMatchersTest),
    pub setup: unsafe fn(*mut SimdShuffleTestCanonicalHalfSizeMatchersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_CANONICAL_HALF_SIZE_MATCHERS_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestCanonicalHalfSizeMatchersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestCanonicalHalfSizeMatchersTestVtable {
        destroy: SimdShuffleTestCanonicalHalfSizeMatchersTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestCanonicalHalfSizeMatchersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestCanonicalHalfSizeMatchersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTestPackShuffle4Test {
    pub base: Test,
}

impl SimdShufflePackTestPackShuffle4Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut arr: [u8; 4] = [1, 2, 4, 8];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0b00001001".as_ptr(),
                c"SimdShuffle::PackShuffle4(arr)".as_ptr(),
                &9,
                &SimdShuffle::pack_shuffle4(&raw mut arr as *mut u8),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        810,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK_SHUFFLE4_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_pack_test_pack_shuffle4_test_test_info() {
    *SIMD_SHUFFLE_PACK_TEST_PACK_SHUFFLE4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShufflePackTestPackShuffle4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShufflePackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PackShuffle4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                808,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                808,
            ),
            UniquePtrSimdShufflePackTestPackShuffle4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShufflePackTestPackShuffle4Test>>(TestFactoryImplVtable::<SimdShufflePackTestPackShuffle4Test>::new_simd_shuffle_pack_test_pack_shuffle4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShufflePackTestPackShuffle4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SIMD_SHUFFLE_PACK_TEST_PACK_SHUFFLE4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTestPackShuffle4TestVtable {
    pub destroy: unsafe fn(*mut SimdShufflePackTestPackShuffle4Test),
    pub delete: unsafe fn(*mut SimdShufflePackTestPackShuffle4Test),
    pub set_up: unsafe fn(*mut SimdShufflePackTestPackShuffle4Test),
    pub tear_down: unsafe fn(*mut SimdShufflePackTestPackShuffle4Test),
    pub test_body: unsafe fn(*mut SimdShufflePackTestPackShuffle4Test),
    pub setup: unsafe fn(*mut SimdShufflePackTestPackShuffle4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK_SHUFFLE4_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShufflePackTestPackShuffle4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShufflePackTestPackShuffle4TestVtable {
        destroy: SimdShufflePackTestPackShuffle4Test::destroy,
        delete: |p0| unsafe {
            SimdShufflePackTestPackShuffle4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShufflePackTestPackShuffle4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTestPackBlend8Test {
    pub base: Test,
}

impl SimdShufflePackTestPackBlend8Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut arr: [u8; 8] = [0, 2, 4, 6, 8, 10, 12, 14];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0b11110000".as_ptr(),
                c"SimdShuffle::PackBlend8(arr)".as_ptr(),
                &0b11110000,
                &SimdShuffle::pack_blend8(&raw mut arr as *const u8),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        815,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK_BLEND8_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_pack_test_pack_blend8_test_test_info() {
    *SIMD_SHUFFLE_PACK_TEST_PACK_BLEND8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShufflePackTestPackBlend8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShufflePackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PackBlend8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                813,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                813,
            ),
            UniquePtrSimdShufflePackTestPackBlend8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShufflePackTestPackBlend8Test>>(TestFactoryImplVtable::<SimdShufflePackTestPackBlend8Test>::new_simd_shuffle_pack_test_pack_blend8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShufflePackTestPackBlend8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SIMD_SHUFFLE_PACK_TEST_PACK_BLEND8_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTestPackBlend8TestVtable {
    pub destroy: unsafe fn(*mut SimdShufflePackTestPackBlend8Test),
    pub delete: unsafe fn(*mut SimdShufflePackTestPackBlend8Test),
    pub set_up: unsafe fn(*mut SimdShufflePackTestPackBlend8Test),
    pub tear_down: unsafe fn(*mut SimdShufflePackTestPackBlend8Test),
    pub test_body: unsafe fn(*mut SimdShufflePackTestPackBlend8Test),
    pub setup: unsafe fn(*mut SimdShufflePackTestPackBlend8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK_BLEND8_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShufflePackTestPackBlend8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShufflePackTestPackBlend8TestVtable {
        destroy: SimdShufflePackTestPackBlend8Test::destroy,
        delete: |p0| unsafe {
            SimdShufflePackTestPackBlend8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShufflePackTestPackBlend8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTestPackBlend4Test {
    pub base: Test,
}

impl SimdShufflePackTestPackBlend4Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut arr: [u8; 4] = [0, 2, 4, 6];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0b11110000".as_ptr(),
                c"SimdShuffle::PackBlend4(arr)".as_ptr(),
                &0b11110000,
                &SimdShuffle::pack_blend4(&raw mut arr as *const u8),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        820,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK_BLEND4_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_pack_test_pack_blend4_test_test_info() {
    *SIMD_SHUFFLE_PACK_TEST_PACK_BLEND4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShufflePackTestPackBlend4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShufflePackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PackBlend4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                818,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                818,
            ),
            UniquePtrSimdShufflePackTestPackBlend4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShufflePackTestPackBlend4Test>>(TestFactoryImplVtable::<SimdShufflePackTestPackBlend4Test>::new_simd_shuffle_pack_test_pack_blend4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShufflePackTestPackBlend4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SIMD_SHUFFLE_PACK_TEST_PACK_BLEND4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTestPackBlend4TestVtable {
    pub destroy: unsafe fn(*mut SimdShufflePackTestPackBlend4Test),
    pub delete: unsafe fn(*mut SimdShufflePackTestPackBlend4Test),
    pub set_up: unsafe fn(*mut SimdShufflePackTestPackBlend4Test),
    pub tear_down: unsafe fn(*mut SimdShufflePackTestPackBlend4Test),
    pub test_body: unsafe fn(*mut SimdShufflePackTestPackBlend4Test),
    pub setup: unsafe fn(*mut SimdShufflePackTestPackBlend4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK_BLEND4_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShufflePackTestPackBlend4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShufflePackTestPackBlend4TestVtable {
        destroy: SimdShufflePackTestPackBlend4Test::destroy,
        delete: |p0| unsafe {
            SimdShufflePackTestPackBlend4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShufflePackTestPackBlend4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTestPack4LanesTest {
    pub base: Test,
}

impl SimdShufflePackTestPack4LanesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut arr: [u8; 4] = [1, 8, 0xa0, 0x7c];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0x7ca00801".as_ptr(),
                c"SimdShuffle::Pack4Lanes(arr)".as_ptr(),
                &0x7ca00801,
                &SimdShuffle::pack4_lanes(&raw mut arr as *const u8),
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        825,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK4_LANES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_pack_test_pack4_lanes_test_test_info() {
    *SIMD_SHUFFLE_PACK_TEST_PACK4_LANES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShufflePackTestPack4LanesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShufflePackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Pack4Lanes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                823,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                823,
            ),
            UniquePtrSimdShufflePackTestPack4LanesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShufflePackTestPack4LanesTest>>(TestFactoryImplVtable::<SimdShufflePackTestPack4LanesTest>::new_simd_shuffle_pack_test_pack4_lanes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShufflePackTestPack4LanesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SIMD_SHUFFLE_PACK_TEST_PACK4_LANES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTestPack4LanesTestVtable {
    pub destroy: unsafe fn(*mut SimdShufflePackTestPack4LanesTest),
    pub delete: unsafe fn(*mut SimdShufflePackTestPack4LanesTest),
    pub set_up: unsafe fn(*mut SimdShufflePackTestPack4LanesTest),
    pub tear_down: unsafe fn(*mut SimdShufflePackTestPack4LanesTest),
    pub test_body: unsafe fn(*mut SimdShufflePackTestPack4LanesTest),
    pub setup: unsafe fn(*mut SimdShufflePackTestPack4LanesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK4_LANES_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShufflePackTestPack4LanesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShufflePackTestPack4LanesTestVtable {
        destroy: SimdShufflePackTestPack4LanesTest::destroy,
        delete: |p0| unsafe {
            SimdShufflePackTestPack4LanesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShufflePackTestPack4LanesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTestPack16LanesTest {
    pub base: Test,
}

impl SimdShufflePackTestPack16LanesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut arr: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let mut imms: [u32; 4] = [0; 4];
        SimdShuffle::pack16_lanes(&raw mut imms as *mut u32, &raw mut arr as *const u8);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_4>>::call::<
                [u32; 4],
                ElementsAreMatcher<TupleI32I32I32_4>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_4>>(elements_are_i32_i32(
                    0x03020100, 0x07060504, 0x0b0a0908, 0x0f0e0d0c,
                )),
                c"imms".as_ptr(),
                &raw const imms,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        833,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK16_LANES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_pack_test_pack16_lanes_test_test_info() {
    *SIMD_SHUFFLE_PACK_TEST_PACK16_LANES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShufflePackTestPack16LanesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShufflePackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Pack16Lanes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                828,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                828,
            ),
            UniquePtrSimdShufflePackTestPack16LanesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShufflePackTestPack16LanesTest>>(TestFactoryImplVtable::<SimdShufflePackTestPack16LanesTest>::new_simd_shuffle_pack_test_pack16_lanes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShufflePackTestPack16LanesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SIMD_SHUFFLE_PACK_TEST_PACK16_LANES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShufflePackTestPack16LanesTestVtable {
    pub destroy: unsafe fn(*mut SimdShufflePackTestPack16LanesTest),
    pub delete: unsafe fn(*mut SimdShufflePackTestPack16LanesTest),
    pub set_up: unsafe fn(*mut SimdShufflePackTestPack16LanesTest),
    pub tear_down: unsafe fn(*mut SimdShufflePackTestPack16LanesTest),
    pub test_body: unsafe fn(*mut SimdShufflePackTestPack16LanesTest),
    pub setup: unsafe fn(*mut SimdShufflePackTestPack16LanesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK16_LANES_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShufflePackTestPack16LanesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShufflePackTestPack16LanesTestVtable {
        destroy: SimdShufflePackTestPack16LanesTest::destroy,
        delete: |p0| unsafe {
            SimdShufflePackTestPack16LanesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShufflePackTestPack16LanesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatchVpshufdTest {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatchVpshufdTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(shuffle32x8, [u8; 8]);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x8_shuffle(
                        &array::<u8, 32> {
                            __elems: [
                                12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 28, 29, 30, 31, 24, 25, 26, 27,
                                20, 21, 22, 23, 16, 17, 18, 19
                            ]
                        },
                        shuffle32x8 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        842,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x8Shuffle( {{12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 28, 29, 30, 31, 24, 25, 26, 27, 20, 21, 22, 23, 16, 17, 18, 19}}, shuffle32x8)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[0]".as_ptr(),
                c"3".as_ptr(),
                &raw const (*shuffle32x8)[0],
                &3,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        844,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[1]".as_ptr(),
                c"2".as_ptr(),
                &raw const (*shuffle32x8)[1],
                &2,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        845,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[2]".as_ptr(),
                c"1".as_ptr(),
                &raw const (*shuffle32x8)[2],
                &1,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        846,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[3]".as_ptr(),
                c"0".as_ptr(),
                &raw const (*shuffle32x8)[3],
                &0,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        847,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[4]".as_ptr(),
                c"7".as_ptr(),
                &raw const (*shuffle32x8)[4],
                &7,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        848,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[5]".as_ptr(),
                c"6".as_ptr(),
                &raw const (*shuffle32x8)[5],
                &6,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        849,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[6]".as_ptr(),
                c"5".as_ptr(),
                &raw const (*shuffle32x8)[6],
                &5,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        850,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[7]".as_ptr(),
                c"4".as_ptr(),
                &raw const (*shuffle32x8)[7],
                &4,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        851,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut control: u8 = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_vpshufd(
                        shuffle32x8 as *const u8,
                        &raw mut control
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        854,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchVpshufd(shuffle32x8, &control)".as_ptr(),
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
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"control".as_ptr(),
                c"0b00'01'10'11".as_ptr(),
                &raw const control,
                &0b00_01_10_11,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        855,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_VPSHUFD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match_vpshufd_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH_VPSHUFD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatchVpshufdTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatchVpshufd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                837,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                837,
            ),
            UniquePtrSimdShuffleTestTryMatchVpshufdTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatchVpshufdTest>>(TestFactoryImplVtable::<SimdShuffleTestTryMatchVpshufdTest>::new_simd_shuffle_test_try_match_vpshufd_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatchVpshufdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH_VPSHUFD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatchVpshufdTestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatchVpshufdTest),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatchVpshufdTest),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatchVpshufdTest),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatchVpshufdTest),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatchVpshufdTest),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatchVpshufdTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_VPSHUFD_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatchVpshufdTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatchVpshufdTestVtable {
        destroy: SimdShuffleTestTryMatchVpshufdTest::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatchVpshufdTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatchVpshufdTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatchShufps256Test {
    pub base: SimdShuffleTest,
}

impl SimdShuffleTestTryMatchShufps256Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(shuffle32x8, [u8; 8]);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match32x8_shuffle(
                        &array::<u8, 32> {
                            __elems: [
                                12, 13, 14, 15, 8, 9, 10, 11, 36, 37, 38, 39, 32, 33, 34, 35, 28, 29, 30, 31, 24, 25,
                                26, 27, 52, 53, 54, 55, 48, 49, 50, 51
                            ]
                        },
                        shuffle32x8 as *mut u8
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        863,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryMatch32x8Shuffle( {{12, 13, 14, 15, 8, 9, 10, 11, 36, 37, 38, 39, 32, 33, 34, 35, 28, 29, 30, 31, 24, 25, 26, 27, 52, 53, 54, 55, 48, 49, 50, 51}}, shuffle32x8)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[0]".as_ptr(),
                c"3".as_ptr(),
                &raw const (*shuffle32x8)[0],
                &3,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        864,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[1]".as_ptr(),
                c"2".as_ptr(),
                &raw const (*shuffle32x8)[1],
                &2,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        865,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[2]".as_ptr(),
                c"9".as_ptr(),
                &raw const (*shuffle32x8)[2],
                &9,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        866,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[3]".as_ptr(),
                c"8".as_ptr(),
                &raw const (*shuffle32x8)[3],
                &8,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        867,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[4]".as_ptr(),
                c"7".as_ptr(),
                &raw const (*shuffle32x8)[4],
                &7,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        868,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[5]".as_ptr(),
                c"6".as_ptr(),
                &raw const (*shuffle32x8)[5],
                &6,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        869,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[6]".as_ptr(),
                c"13".as_ptr(),
                &raw const (*shuffle32x8)[6],
                &13,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        870,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"shuffle32x8[7]".as_ptr(),
                c"12".as_ptr(),
                &raw const (*shuffle32x8)[7],
                &12,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        871,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut control: u8 = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SimdShuffleTest::try_match_shufps256(
                        shuffle32x8 as *const u8,
                        &raw mut control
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
                            __data: c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        874,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryMatchShufps256(shuffle32x8, &control)".as_ptr(),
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
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"control".as_ptr(),
                c"0b00'01'10'11".as_ptr(),
                &raw const control,
                &0b00_01_10_11,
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
                        c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                        875,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_SHUFPS256_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match_shufps256_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH_SHUFPS256_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimdShuffleTestTryMatchShufps256Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SimdShuffleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMatchShufps256".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                858,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".as_ptr(),
                858,
            ),
            UniquePtrSimdShuffleTestTryMatchShufps256Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimdShuffleTestTryMatchShufps256Test>>(TestFactoryImplVtable::<SimdShuffleTestTryMatchShufps256Test>::new_simd_shuffle_test_try_match_shufps256_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimdShuffleTestTryMatchShufps256Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimdShuffleTest::construct(this as *mut SimdShuffleTest);
        (*this).base.base.vptr =
            &raw const SIMD_SHUFFLE_TEST_TRY_MATCH_SHUFPS256_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimdShuffleTest::destroy(this as *mut SimdShuffleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTestTryMatchShufps256TestVtable {
    pub destroy: unsafe fn(*mut SimdShuffleTestTryMatchShufps256Test),
    pub delete: unsafe fn(*mut SimdShuffleTestTryMatchShufps256Test),
    pub set_up: unsafe fn(*mut SimdShuffleTestTryMatchShufps256Test),
    pub tear_down: unsafe fn(*mut SimdShuffleTestTryMatchShufps256Test),
    pub test_body: unsafe fn(*mut SimdShuffleTestTryMatchShufps256Test),
    pub setup: unsafe fn(*mut SimdShuffleTestTryMatchShufps256Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_SHUFPS256_TEST_VTABLE: rt::Const<(
    rt::VTable<SimdShuffleTestTryMatchShufps256TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimdShuffleTestTryMatchShufps256TestVtable {
        destroy: SimdShuffleTestTryMatchShufps256Test::destroy,
        delete: |p0| unsafe {
            SimdShuffleTestTryMatchShufps256Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimdShuffleTestTryMatchShufps256Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
