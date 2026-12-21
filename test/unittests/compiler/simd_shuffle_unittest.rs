// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/simd-shuffle-unittest.cc

use std::ptr;
use crate::lib::array::{array, array_31, array_34};
use crate::lib::iterator::eq_wrap_iter;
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
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::src::base::macros::arraysize;
use crate::src::compiler::backend::simd_shuffle::{CanonicalShuffle, SimdShuffle};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::elements_are_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_simd_shuffle_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_false_2,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

/// Helper to make calls to private shuffle functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleTest {
    pub base: Test,
}

rt::derives!(SimdShuffleTest, base: Test);

impl SimdShuffleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        shuffle: Ptr<array<u8, 16>>,
        needs_swap: Ptr<bool>,
        is_swizzle: Ptr<bool>,
    ) {
        SimdShuffle::canonicalize_shuffle::<16>(inputs_equal, shuffle.index_mut(0), needs_swap, is_swizzle);
    }

    #[inline]
    pub unsafe fn canonicalize_half_shuffle(
        inputs_equal: bool,
        shuffle: Ptr<array<u8, 8>>,
        needs_swap: Ptr<bool>,
        is_swizzle: Ptr<bool>,
    ) {
        SimdShuffle::canonicalize_shuffle::<8>(inputs_equal, shuffle.index_mut(0), needs_swap, is_swizzle);
    }

    #[inline]
    pub unsafe fn try_match_identity(shuffle: Ptr<array<u8, 16>>) -> bool {
        SimdShuffle::try_match_identity(shuffle.index(0))
    }

    #[inline]
    pub unsafe fn try_match_splat_16(shuffle: Ptr<array<u8, 16>>, index: Ptr<i32>) -> bool {
        SimdShuffle::try_match_splat_16(shuffle.index(0), index)
    }

    #[inline]
    pub unsafe fn try_match_splat<const LANES: i32, const N: usize>(
        shuffle: Ptr<array<u8, 16>>,
        index: Ptr<i32>,
    ) -> bool {
        SimdShuffle::try_match_splat::<LANES, N>(shuffle.index(0), index)
    }

    #[inline]
    pub unsafe fn try_match64x1_shuffle(shuffle: Ptr<array<u8, 16>>, shuffle64x1: Ptr<u8>) -> bool {
        SimdShuffle::try_match64x1_shuffle(shuffle.index(0), shuffle64x1)
    }

    #[inline]
    pub unsafe fn try_match64x2_shuffle(shuffle: Ptr<array<u8, 16>>, shuffle64x2: Ptr<u8>) -> bool {
        SimdShuffle::try_match64x2_shuffle(shuffle.index(0), shuffle64x2)
    }

    #[inline]
    pub unsafe fn try_match32x1_shuffle(shuffle: Ptr<array<u8, 16>>, shuffle32x1: Ptr<u8>) -> bool {
        SimdShuffle::try_match32x1_shuffle(shuffle.index(0), shuffle32x1)
    }

    #[inline]
    pub unsafe fn try_match32x2_shuffle(shuffle: Ptr<array<u8, 16>>, shuffle32x2: Ptr<u8>) -> bool {
        SimdShuffle::try_match32x2_shuffle(shuffle.index(0), shuffle32x2)
    }

    #[inline]
    pub unsafe fn try_match32x4_shuffle(shuffle: Ptr<array<u8, 16>>, shuffle32x4: Ptr<u8>) -> bool {
        SimdShuffle::try_match32x4_shuffle(shuffle.index(0), shuffle32x4)
    }

    #[inline]
    pub unsafe fn try_match32x8_shuffle(shuffle: Ptr<array<u8, 32>>, shuffle32x8: Ptr<u8>) -> bool {
        SimdShuffle::try_match32x8_shuffle(shuffle.index(0), shuffle32x8)
    }

    #[inline]
    pub unsafe fn try_match32x4_reverse(shuffle32x4: Ptr<u8>) -> bool {
        SimdShuffle::try_match32x4_reverse(shuffle32x4)
    }

    #[inline]
    pub unsafe fn try_match32x4_one_lane_swizzle(shuffle32x4: Ptr<u8>, from: Ptr<u8>, to: Ptr<u8>) -> bool {
        SimdShuffle::try_match32x4_one_lane_swizzle(shuffle32x4, from, to)
    }

    #[inline]
    pub unsafe fn try_match16x1_shuffle(shuffle: Ptr<array<u8, 16>>, shuffle16x1: Ptr<u8>) -> bool {
        SimdShuffle::try_match16x1_shuffle(shuffle.index(0), shuffle16x1)
    }

    #[inline]
    pub unsafe fn try_match16x2_shuffle(shuffle: Ptr<array<u8, 16>>, shuffle16x2: Ptr<u8>) -> bool {
        SimdShuffle::try_match16x2_shuffle(shuffle.index(0), shuffle16x2)
    }

    #[inline]
    pub unsafe fn try_match16x4_shuffle(shuffle: Ptr<array<u8, 16>>, shuffle16x4: Ptr<u8>) -> bool {
        SimdShuffle::try_match16x4_shuffle(shuffle.index(0), shuffle16x4)
    }

    #[inline]
    pub unsafe fn try_match16x8_shuffle(shuffle: Ptr<array<u8, 16>>, shuffle16x8: Ptr<u8>) -> bool {
        SimdShuffle::try_match16x8_shuffle(shuffle.index(0), shuffle16x8)
    }

    #[inline]
    pub unsafe fn try_match_concat(shuffle: Ptr<array<u8, 16>>, offset: Ptr<u8>) -> bool {
        SimdShuffle::try_match_concat(shuffle.index(0), offset)
    }

    #[inline]
    pub unsafe fn try_match_blend(shuffle: Ptr<array<u8, 16>>) -> bool {
        SimdShuffle::try_match_blend(shuffle.index(0))
    }

    #[inline]
    pub unsafe fn try_match_vpshufd(shuffle32x8: Ptr<u8>, control: Ptr<u8>) -> bool {
        SimdShuffle::try_match_vpshufd(shuffle32x8, control)
    }

    #[inline]
    pub unsafe fn try_match_shufps256(shuffle32x8: Ptr<u8>, control: Ptr<u8>) -> bool {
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
    type_info: ptr::null(),
    slots: SimdShuffleTestVtable {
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
pub struct SimdShuffleTestCanonicalizeShuffleTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestCanonicalizeShuffleTest, base: SimdShuffleTest);

impl SimdShuffleTestCanonicalizeShuffleTest {
    pub unsafe fn test_body(&self) {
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
            {
                let mut shuffle = test_shuffles.p().cast::<TestShuffle<16, 16>>().add(i).non_canonical;
                SimdShuffleTest::canonicalize_shuffle(!inputs_equal, shuffle.p(), needs_swap_2.p(), is_swizzle_2.p());
                expect_eq!(shuffle.p(), test_shuffles.p().cast::<TestShuffle<16, 16>>().add(i).canonical.p(), array<u8, 16>, array<u8, 16>, c"shuffle", c"test_shuffles[i].canonical", c"../../test/unittests/compiler/simd-shuffle-unittest.cc", 162);
                expect_eq!(
                    needs_swap_2.p(),
                    test_shuffles.p().cast::<TestShuffle<16, 16>>().add(i).needs_swap.p(),
                    bool,
                    bool,
                    c"needs_swap",
                    c"test_shuffles[i].needs_swap",
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
                    163
                );
                expect_eq_2!(
                    is_swizzle_2.p(),
                    test_shuffles.p().cast::<TestShuffle<16, 16>>().add(i).is_swizzle.p(),
                    bool,
                    bool,
                    c"is_swizzle",
                    c"test_shuffles[i].is_swizzle",
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
                    164
                );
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
            {
                let mut shuffle = test_swizzles.p().cast::<TestShuffle<16, 16>>().add(i).non_canonical;
                SimdShuffleTest::canonicalize_shuffle(inputs_equal, shuffle.p(), needs_swap_2.p(), is_swizzle_2.p());
                expect_eq!(shuffle.p(), test_swizzles.p().cast::<TestShuffle<16, 16>>().add(i).canonical.p(), array<u8, 16>, array<u8, 16>, c"shuffle", c"test_swizzles[i].canonical", c"../../test/unittests/compiler/simd-shuffle-unittest.cc", 193);
                expect_eq!(
                    needs_swap_2.p(),
                    test_swizzles.p().cast::<TestShuffle<16, 16>>().add(i).needs_swap.p(),
                    bool,
                    bool,
                    c"needs_swap",
                    c"test_swizzles[i].needs_swap",
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
                    194
                );
                expect_eq_2!(
                    is_swizzle_2.p(),
                    test_swizzles.p().cast::<TestShuffle<16, 16>>().add(i).is_swizzle.p(),
                    bool,
                    bool,
                    c"is_swizzle",
                    c"test_swizzles[i].is_swizzle",
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
                    195
                );
            }
            i += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"CanonicalizeShuffle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 128)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 128), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 128), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestCanonicalizeShuffleTest>(TestFactoryImpl::<SimdShuffleTestCanonicalizeShuffleTest>::new_simd_shuffle_test_canonicalize_shuffle_test())).0).release().cast())
    };
}

impl SimdShuffleTestCanonicalizeShuffleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_CANONICALIZE_SHUFFLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestCanonicalizeShuffleTestVtable {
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
pub struct SimdShuffleTestCanonicalizeHalfShuffleTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestCanonicalizeHalfShuffleTest, base: SimdShuffleTest);

impl SimdShuffleTestCanonicalizeHalfShuffleTest {
    pub unsafe fn test_body(&self) {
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
            {
                let mut shuffle = test_shuffles.p().cast::<TestShuffle<8, 8>>().add(i).non_canonical;
                SimdShuffleTest::canonicalize_half_shuffle(
                    !inputs_equal,
                    shuffle.p(),
                    needs_swap_2.p(),
                    is_swizzle_2.p(),
                );
                expect_eq!(shuffle.p(), test_shuffles.p().cast::<TestShuffle<8, 8>>().add(i).canonical.p(), array<u8, 8>, array<u8, 8>, c"shuffle", c"test_shuffles[i].canonical", c"../../test/unittests/compiler/simd-shuffle-unittest.cc", 233);
                expect_eq!(
                    needs_swap_2.p(),
                    test_shuffles.p().cast::<TestShuffle<8, 8>>().add(i).needs_swap.p(),
                    bool,
                    bool,
                    c"needs_swap",
                    c"test_shuffles[i].needs_swap",
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
                    234
                );
                expect_eq_2!(
                    is_swizzle_2.p(),
                    test_shuffles.p().cast::<TestShuffle<8, 8>>().add(i).is_swizzle.p(),
                    bool,
                    bool,
                    c"is_swizzle",
                    c"test_shuffles[i].is_swizzle",
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
                    235
                );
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
            {
                let mut shuffle = test_swizzles.p().cast::<TestShuffle<8, 8>>().add(i).non_canonical;
                SimdShuffleTest::canonicalize_half_shuffle(
                    inputs_equal,
                    shuffle.p(),
                    needs_swap_2.p(),
                    is_swizzle_2.p(),
                );
                expect_eq!(shuffle.p(), test_swizzles.p().cast::<TestShuffle<8, 8>>().add(i).canonical.p(), array<u8, 8>, array<u8, 8>, c"shuffle", c"test_swizzles[i].canonical", c"../../test/unittests/compiler/simd-shuffle-unittest.cc", 274);
                expect_eq!(
                    needs_swap_2.p(),
                    test_swizzles.p().cast::<TestShuffle<8, 8>>().add(i).needs_swap.p(),
                    bool,
                    bool,
                    c"needs_swap",
                    c"test_swizzles[i].needs_swap",
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
                    275
                );
                expect_eq_2!(
                    is_swizzle_2.p(),
                    test_swizzles.p().cast::<TestShuffle<8, 8>>().add(i).is_swizzle.p(),
                    bool,
                    bool,
                    c"is_swizzle",
                    c"test_swizzles[i].is_swizzle",
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
                    276
                );
            }
            i += 1;
        }
    }
}

pub static SIMD_SHUFFLE_TEST_CANONICALIZE_HALF_SHUFFLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_canonicalize_half_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_CANONICALIZE_HALF_SHUFFLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"CanonicalizeHalfShuffle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 199)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 199), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 199), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestCanonicalizeHalfShuffleTest>(TestFactoryImpl::<SimdShuffleTestCanonicalizeHalfShuffleTest>::new_simd_shuffle_test_canonicalize_half_shuffle_test())).0).release().cast())
    };
}

impl SimdShuffleTestCanonicalizeHalfShuffleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_CANONICALIZE_HALF_SHUFFLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestCanonicalizeHalfShuffleTestVtable {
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
pub struct SimdShuffleTestTryMatchIdentityTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatchIdentityTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatchIdentityTest {
    pub unsafe fn test_body(&self) {
        // Match shuffle that returns first source operand.
        expect_true!(
            SimdShuffleTest::try_match_identity(Ptr::to(&mut array::<u8, 16> {
                __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
            })),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchIdentity( {{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15}})",
            283
        );
        // The non-canonicalized identity shuffle doesn't match.
        expect_false!(
            SimdShuffleTest::try_match_identity(Ptr::to(&mut array::<u8, 16> {
                __elems: [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31]
            })),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchIdentity( {{16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31}})",
            286
        );
        // Even one lane out of place is not an identity shuffle.
        expect_false_2!(
            SimdShuffleTest::try_match_identity(Ptr::to(&mut array::<u8, 16> {
                __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 31]
            })),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchIdentity( {{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 31}})",
            289
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_IDENTITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match_identity_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH_IDENTITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryMatchIdentity".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 280)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 280), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 280), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatchIdentityTest>(TestFactoryImpl::<SimdShuffleTestTryMatchIdentityTest>::new_simd_shuffle_test_try_match_identity_test())).0).release().cast())
    };
}

impl SimdShuffleTestTryMatchIdentityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH_IDENTITY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatchIdentityTestVtable {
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
pub struct SimdShuffleTestTryMatchSplatTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatchSplatTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatchSplatTest {
    pub unsafe fn test_body(&self) {
        let mut index: i32 = 0;
        // All lanes from the same 32 bit source lane.
        expect_true!(
            SimdShuffleTest::try_match_splat::<4, 4>(
                Ptr::to(&mut array::<u8, 16> { __elems: [4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7] }),
                index.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchSplat<4>( {{4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7}}, &index)",
            296
        );
        expect_eq!(
            Ptr::to(&mut 1),
            index.p(),
            i32,
            i32,
            c"1",
            c"index",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            297
        );
        // It shouldn't match for other vector shapes.
        expect_false!(
            SimdShuffleTest::try_match_splat::<8, 2>(
                Ptr::to(&mut array::<u8, 16> { __elems: [4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7] }),
                index.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchSplat<8>( {{4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7}}, &index)",
            300
        );
        expect_false!(
            SimdShuffleTest::try_match_splat_16(
                Ptr::to(&mut array::<u8, 16> { __elems: [4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7] }),
                index.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchSplat<16>( {{4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7}}, &index)",
            302
        );
        // All lanes from the same 16 bit source lane.
        expect_true!(
            SimdShuffleTest::try_match_splat::<8, 2>(
                Ptr::to(&mut array::<u8, 16> {
                    __elems: [16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17]
                }),
                index.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchSplat<8>( {{16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17}}, &index)",
            306
        );
        expect_eq!(
            Ptr::to(&mut 8),
            index.p(),
            i32,
            i32,
            c"8",
            c"index",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            307
        );
        // It shouldn't match for other vector shapes.
        expect_false!(
            SimdShuffleTest::try_match_splat::<4, 4>(
                Ptr::to(&mut array::<u8, 16> {
                    __elems: [16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17]
                }),
                index.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchSplat<4>( {{16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17}}, &index)",
            311
        );
        expect_false!(
            SimdShuffleTest::try_match_splat_16(
                Ptr::to(&mut array::<u8, 16> {
                    __elems: [16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17]
                }),
                index.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchSplat<16>( {{16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17, 16, 17}}, &index)",
            314
        );
        // All lanes from the same 8 bit source lane.
        expect_true!(
            SimdShuffleTest::try_match_splat_16(
                Ptr::to(&mut array::<u8, 16> { __elems: [7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7] }),
                index.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchSplat<16>( {{7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7}}, &index)",
            317
        );
        expect_eq!(
            Ptr::to(&mut 7),
            index.p(),
            i32,
            i32,
            c"7",
            c"index",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            318
        );
        // It shouldn't match for other vector shapes.
        expect_false!(
            SimdShuffleTest::try_match_splat::<4, 4>(
                Ptr::to(&mut array::<u8, 16> { __elems: [7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7] }),
                index.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchSplat<4>( {{7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7}}, &index)",
            321
        );
        expect_false_2!(
            SimdShuffleTest::try_match_splat::<8, 2>(
                Ptr::to(&mut array::<u8, 16> { __elems: [7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7] }),
                index.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchSplat<8>( {{7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7}}, &index)",
            323
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_SPLAT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match_splat_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH_SPLAT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TryMatchSplat".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    292,
                ))
                .0,
            ),
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                292,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                292,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatchSplatTest>(
                    TestFactoryImpl::<SimdShuffleTestTryMatchSplatTest>::new_simd_shuffle_test_try_match_splat_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SimdShuffleTestTryMatchSplatTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH_SPLAT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatchSplatTestVtable {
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
pub struct SimdShuffleTestTryMatchConcatTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatchConcatTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatchConcatTest {
    pub unsafe fn test_body(&self) {
        let mut offset: u8 = 0;
        // Ascending indices, jump at end to same input (concatenating swizzle).
        expect_true!(
            SimdShuffleTest::try_match_concat(
                Ptr::to(&mut array::<u8, 16> { __elems: [3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2] }),
                offset.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchConcat( {{3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2}}, &offset)",
            330
        );
        expect_eq!(
            Ptr::to(&mut 3),
            offset.p(),
            i32,
            u8,
            c"3",
            c"offset",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            331
        );
        // Ascending indices, jump at end to other input (concatenating shuffle).
        expect_true!(
            SimdShuffleTest::try_match_concat(
                Ptr::to(&mut array::<u8, 16> { __elems: [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19] }),
                offset.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchConcat( {{4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19}}, &offset)",
            334
        );
        expect_eq!(
            Ptr::to(&mut 4),
            offset.p(),
            i32,
            u8,
            c"4",
            c"offset",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            335
        );
        // Shuffles that should not match:
        // Ascending indices, but jump isn't at end/beginning.
        expect_false!(
            SimdShuffleTest::try_match_concat(
                Ptr::to(&mut array::<u8, 16> { __elems: [3, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6] }),
                offset.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchConcat( {{3, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6}}, &offset)",
            340
        );
        // Ascending indices, but multiple jumps.
        expect_false_2!(
            SimdShuffleTest::try_match_concat(
                Ptr::to(&mut array::<u8, 16> { __elems: [0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3] }),
                offset.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchConcat( {{0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3}}, &offset)",
            343
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_CONCAT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match_concat_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH_CONCAT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TryMatchConcat".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    326,
                ))
                .0,
            ),
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                326,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                326,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatchConcatTest>(
                    TestFactoryImpl::<SimdShuffleTestTryMatchConcatTest>::new_simd_shuffle_test_try_match_concat_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SimdShuffleTestTryMatchConcatTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH_CONCAT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatchConcatTestVtable {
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
pub struct SimdShuffleTestTryMatch32x1ShuffleTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatch32x1ShuffleTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatch32x1ShuffleTest {
    pub unsafe fn test_body(&self) {
        let mut shuffle32x1: u8 = 0;
        expect_true!(
            SimdShuffleTest::try_match32x1_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 14, 15, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle32x1.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x1Shuffle({{12, 13, 14, 15}}, &shuffle32x1)",
            348
        );
        expect_eq!(
            Ptr::to(&mut 3),
            shuffle32x1.p(),
            i32,
            u8,
            c"3",
            c"shuffle32x1",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            349
        );
        expect_true!(
            SimdShuffleTest::try_match32x1_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [16, 17, 18, 19, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle32x1.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x1Shuffle({{16, 17, 18, 19}}, &shuffle32x1)",
            350
        );
        expect_eq!(
            Ptr::to(&mut 4),
            shuffle32x1.p(),
            i32,
            u8,
            c"4",
            c"shuffle32x1",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            351
        );
        expect_false!(
            SimdShuffleTest::try_match32x1_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [3, 4, 5, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle32x1.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x1Shuffle({{3, 4, 5, 6}}, &shuffle32x1)",
            353
        );
        expect_false_2!(
            SimdShuffleTest::try_match32x1_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [19, 18, 17, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle32x1.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x1Shuffle({{19, 18, 17, 16}}, &shuffle32x1)",
            354
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X1_SHUFFLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match32x1_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH32X1_SHUFFLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryMatch32x1Shuffle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 346)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 346), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 346), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatch32x1ShuffleTest>(TestFactoryImpl::<SimdShuffleTestTryMatch32x1ShuffleTest>::new_simd_shuffle_test_try_match32x1_shuffle_test())).0).release().cast())
    };
}

impl SimdShuffleTestTryMatch32x1ShuffleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH32X1_SHUFFLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatch32x1ShuffleTestVtable {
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
pub struct SimdShuffleTestTryMatch32x2ShuffleTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatch32x2ShuffleTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatch32x2ShuffleTest {
    pub unsafe fn test_body(&self) {
        let mut shuffle32x2 = rt::room!([u8; 2]);
        expect_true!(
            SimdShuffleTest::try_match32x2_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 14, 15, 8, 9, 10, 11, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle32x2.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x2Shuffle({{12, 13, 14, 15, 8, 9, 10, 11}}, shuffle32x2)",
            360
        );
        expect_eq!(
            Ptr::to(&mut 3),
            shuffle32x2[0].p(),
            i32,
            u8,
            c"3",
            c"shuffle32x2[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            361
        );
        expect_eq!(
            Ptr::to(&mut 2),
            shuffle32x2[1].p(),
            i32,
            u8,
            c"2",
            c"shuffle32x2[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            362
        );
        expect_true!(
            SimdShuffleTest::try_match32x2_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [4, 5, 6, 7, 16, 17, 18, 19, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle32x2.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x2Shuffle({{4, 5, 6, 7, 16, 17, 18, 19}}, shuffle32x2)",
            364
        );
        expect_eq!(
            Ptr::to(&mut 1),
            shuffle32x2[0].p(),
            i32,
            u8,
            c"1",
            c"shuffle32x2[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            365
        );
        expect_eq!(
            Ptr::to(&mut 4),
            shuffle32x2[1].p(),
            i32,
            u8,
            c"4",
            c"shuffle32x2[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            366
        );
        expect_false!(
            SimdShuffleTest::try_match32x2_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [3, 4, 5, 6, 16, 17, 18, 19, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle32x2.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x2Shuffle({{3, 4, 5, 6, 16, 17, 18, 19}}, shuffle32x2)",
            369
        );
        expect_false_2!(
            SimdShuffleTest::try_match32x2_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [4, 5, 6, 7, 19, 18, 17, 16, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle32x2.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x2Shuffle({{4, 5, 6, 7, 19, 18, 17, 16}}, shuffle32x2)",
            372
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X2_SHUFFLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match32x2_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH32X2_SHUFFLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryMatch32x2Shuffle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 357)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 357), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 357), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatch32x2ShuffleTest>(TestFactoryImpl::<SimdShuffleTestTryMatch32x2ShuffleTest>::new_simd_shuffle_test_try_match32x2_shuffle_test())).0).release().cast())
    };
}

impl SimdShuffleTestTryMatch32x2ShuffleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH32X2_SHUFFLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatch32x2ShuffleTestVtable {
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
pub struct SimdShuffleTestTryMatch32x4ShuffleTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatch32x4ShuffleTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatch32x4ShuffleTest {
    pub unsafe fn test_body(&self) {
        let mut shuffle32x4 = rt::room!([u8; 4]);
        // Match if each group of 4 bytes is from the same 32 bit lane.
        expect_true!(
            SimdShuffleTest::try_match32x4_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19] }),
                shuffle32x4.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x4Shuffle( {{12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19}}, shuffle32x4)",
            380
        );
        expect_eq!(
            Ptr::to(&mut 3),
            shuffle32x4[0].p(),
            i32,
            u8,
            c"3",
            c"shuffle32x4[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            381
        );
        expect_eq!(
            Ptr::to(&mut 2),
            shuffle32x4[1].p(),
            i32,
            u8,
            c"2",
            c"shuffle32x4[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            382
        );
        expect_eq!(
            Ptr::to(&mut 1),
            shuffle32x4[2].p(),
            i32,
            u8,
            c"1",
            c"shuffle32x4[2]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            383
        );
        expect_eq!(
            Ptr::to(&mut 4),
            shuffle32x4[3].p(),
            i32,
            u8,
            c"4",
            c"shuffle32x4[3]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            384
        );
        // Bytes must be in order in the 32 bit lane.
        expect_false!(
            SimdShuffleTest::try_match32x4_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 14, 14, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19] }),
                shuffle32x4.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x4Shuffle( {{12, 13, 14, 14, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19}}, shuffle32x4)",
            388
        );
        // Each group must start with the first byte in the 32 bit lane.
        expect_false_2!(
            SimdShuffleTest::try_match32x4_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [13, 14, 15, 12, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19] }),
                shuffle32x4.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x4Shuffle( {{13, 14, 15, 12, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19}}, shuffle32x4)",
            392
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X4_SHUFFLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match32x4_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH32X4_SHUFFLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryMatch32x4Shuffle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 375)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 375), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 375), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatch32x4ShuffleTest>(TestFactoryImpl::<SimdShuffleTestTryMatch32x4ShuffleTest>::new_simd_shuffle_test_try_match32x4_shuffle_test())).0).release().cast())
    };
}

impl SimdShuffleTestTryMatch32x4ShuffleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH32X4_SHUFFLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatch32x4ShuffleTestVtable {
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
pub struct SimdShuffleTestTryMatch32x8ShuffleTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatch32x8ShuffleTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatch32x8ShuffleTest {
    pub unsafe fn test_body(&self) {
        rt::local!(shuffle32x8, [u8; 8]);
        // Match if each group of 4 bytes is from the same 32 bit lane.
        expect_true!(SimdShuffleTest::try_match32x8_shuffle(Ptr::to(&mut array::<u8, 32> { __elems: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
                28, 29, 30, 31, 0, 1, 2, 3] }), shuffle32x8.cast()), c"../../test/unittests/compiler/simd-shuffle-unittest.cc", c"TryMatch32x8Shuffle( {{12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 0, 1, 2, 3}}, shuffle32x8)", 401);
        expect_eq!(
            Ptr::to(&mut 3),
            shuffle32x8[0].p(),
            i32,
            u8,
            c"3",
            c"shuffle32x8[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            402
        );
        expect_eq!(
            Ptr::to(&mut 2),
            shuffle32x8[1].p(),
            i32,
            u8,
            c"2",
            c"shuffle32x8[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            403
        );
        expect_eq!(
            Ptr::to(&mut 1),
            shuffle32x8[2].p(),
            i32,
            u8,
            c"1",
            c"shuffle32x8[2]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            404
        );
        expect_eq!(
            Ptr::to(&mut 4),
            shuffle32x8[3].p(),
            i32,
            u8,
            c"4",
            c"shuffle32x8[3]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            405
        );
        expect_eq!(
            Ptr::to(&mut 5),
            shuffle32x8[4].p(),
            i32,
            u8,
            c"5",
            c"shuffle32x8[4]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            406
        );
        expect_eq!(
            Ptr::to(&mut 6),
            shuffle32x8[5].p(),
            i32,
            u8,
            c"6",
            c"shuffle32x8[5]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            407
        );
        expect_eq!(
            Ptr::to(&mut 7),
            shuffle32x8[6].p(),
            i32,
            u8,
            c"7",
            c"shuffle32x8[6]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            408
        );
        expect_eq!(
            Ptr::to(&mut 0),
            shuffle32x8[7].p(),
            i32,
            u8,
            c"0",
            c"shuffle32x8[7]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            409
        );
        // Bytes must be in order in the 32 bit lane.
        expect_false!(SimdShuffleTest::try_match32x8_shuffle(Ptr::to(&mut array::<u8, 32> { __elems: [12, 13, 14, 14, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
                28, 29, 30, 31, 0, 1, 2, 3] }), shuffle32x8.cast()), c"../../test/unittests/compiler/simd-shuffle-unittest.cc", c"TryMatch32x8Shuffle( {{12, 13, 14, 14, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 0, 1, 2, 3}}, shuffle32x8)", 414);
        // Each group must start with the first byte in the 32 bit lane.
        expect_false_2!(SimdShuffleTest::try_match32x8_shuffle(Ptr::to(&mut array::<u8, 32> { __elems: [13, 14, 15, 12, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
            28, 29, 30, 31, 0, 1, 2, 3] }), shuffle32x8.cast()), c"../../test/unittests/compiler/simd-shuffle-unittest.cc", c"TryMatch32x8Shuffle( {{13, 14, 15, 12, 8, 9, 10, 11, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 0, 1, 2, 3}}, shuffle32x8)", 419);
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X8_SHUFFLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match32x8_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH32X8_SHUFFLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryMatch32x8Shuffle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 395)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 395), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 395), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatch32x8ShuffleTest>(TestFactoryImpl::<SimdShuffleTestTryMatch32x8ShuffleTest>::new_simd_shuffle_test_try_match32x8_shuffle_test())).0).release().cast())
    };
}

impl SimdShuffleTestTryMatch32x8ShuffleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH32X8_SHUFFLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatch32x8ShuffleTestVtable {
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
pub struct SimdShuffleTestTryMatch32x4ReverseTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatch32x4ReverseTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatch32x4ReverseTest {
    pub unsafe fn test_body(&self) {
        let low_rev = array::<u8, 16> { __elems: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3] };
        let shuffle32x4 = rt::room!(array<u8, 4>);
        // low
        expect_true!(
            SimdShuffleTest::try_match32x4_shuffle(low_rev.p(), shuffle32x4.data_mut()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x4Shuffle(low_rev, shuffle32x4.data())",
            427
        );
        expect_eq!(
            Ptr::to(&mut 3),
            shuffle32x4.index_mut(0),
            i32,
            u8,
            c"3",
            c"shuffle32x4[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            428
        );
        expect_eq!(
            Ptr::to(&mut 2),
            shuffle32x4.index_mut(1),
            i32,
            u8,
            c"2",
            c"shuffle32x4[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            429
        );
        expect_eq!(
            Ptr::to(&mut 1),
            shuffle32x4.index_mut(2),
            i32,
            u8,
            c"1",
            c"shuffle32x4[2]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            430
        );
        expect_eq!(
            Ptr::to(&mut 0),
            shuffle32x4.index_mut(3),
            i32,
            u8,
            c"0",
            c"shuffle32x4[3]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            431
        );
        expect_true!(
            SimdShuffleTest::try_match32x4_reverse(shuffle32x4.data_mut()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x4Reverse(shuffle32x4.data())",
            432
        );
        expect_eq!(
            Ptr::to(&mut SimdShuffle::try_match_canonical(low_rev.p())),
            Ptr::to(&mut CanonicalShuffle::S32x4Reverse),
            CanonicalShuffle,
            CanonicalShuffle,
            c"SimdShuffle::TryMatchCanonical(low_rev)",
            c"SimdShuffle::CanonicalShuffle::kS32x4Reverse",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            434
        );
        // high
        let mut high_rev =
            array::<u8, 16> { __elems: [28, 29, 30, 31, 24, 25, 26, 27, 20, 21, 22, 23, 16, 17, 18, 19] };
        expect_true!(
            SimdShuffleTest::try_match32x4_shuffle(high_rev.p(), shuffle32x4.data_mut()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x4Shuffle(high_rev, shuffle32x4.data())",
            439
        );
        expect_eq!(
            Ptr::to(&mut 7),
            shuffle32x4.index_mut(0),
            i32,
            u8,
            c"7",
            c"shuffle32x4[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            440
        );
        expect_eq!(
            Ptr::to(&mut 6),
            shuffle32x4.index_mut(1),
            i32,
            u8,
            c"6",
            c"shuffle32x4[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            441
        );
        expect_eq!(
            Ptr::to(&mut 5),
            shuffle32x4.index_mut(2),
            i32,
            u8,
            c"5",
            c"shuffle32x4[2]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            442
        );
        expect_eq!(
            Ptr::to(&mut 4),
            shuffle32x4.index_mut(3),
            i32,
            u8,
            c"4",
            c"shuffle32x4[3]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            443
        );
        let mut needs_swap = false;
        let mut is_swizzle = false;
        SimdShuffleTest::canonicalize_shuffle(false, high_rev.p(), needs_swap.p(), is_swizzle.p());
        expect_true!(needs_swap, c"../../test/unittests/compiler/simd-shuffle-unittest.cc", c"needs_swap", 448);
        expect_true!(is_swizzle, c"../../test/unittests/compiler/simd-shuffle-unittest.cc", c"is_swizzle", 449);
        expect_true!(
            SimdShuffleTest::try_match32x4_shuffle(high_rev.p(), shuffle32x4.data_mut()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x4Shuffle(high_rev, shuffle32x4.data())",
            450
        );
        expect_true!(
            SimdShuffleTest::try_match32x4_reverse(shuffle32x4.data_mut()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x4Reverse(shuffle32x4.data())",
            451
        );
        expect_eq_2!(
            Ptr::to(&mut SimdShuffle::try_match_canonical(high_rev.p())),
            Ptr::to(&mut CanonicalShuffle::S32x4Reverse),
            CanonicalShuffle,
            CanonicalShuffle,
            c"SimdShuffle::TryMatchCanonical(high_rev)",
            c"SimdShuffle::CanonicalShuffle::kS32x4Reverse",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            453
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X4_REVERSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match32x4_reverse_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH32X4_REVERSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryMatch32x4Reverse".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 422)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 422), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 422), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatch32x4ReverseTest>(TestFactoryImpl::<SimdShuffleTestTryMatch32x4ReverseTest>::new_simd_shuffle_test_try_match32x4_reverse_test())).0).release().cast())
    };
}

impl SimdShuffleTestTryMatch32x4ReverseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH32X4_REVERSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatch32x4ReverseTestVtable {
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
pub struct SimdShuffleTestTryMatch32x4OneLaneSwizzleTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatch32x4OneLaneSwizzleTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatch32x4OneLaneSwizzleTest {
    pub unsafe fn test_body(&self) {
        let mut shuffle32x4 = rt::room!([u8; 4]);
        let mut from: u8 = 0;
        let mut to: u8 = 0;
        // low
        expect_true!(
            SimdShuffleTest::try_match32x4_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] }),
                shuffle32x4.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x4Shuffle( {{12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15}}, shuffle32x4)",
            463
        );
        expect_eq!(
            Ptr::to(&mut 3),
            shuffle32x4[0].p(),
            i32,
            u8,
            c"3",
            c"shuffle32x4[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            464
        );
        expect_eq!(
            Ptr::to(&mut 1),
            shuffle32x4[1].p(),
            i32,
            u8,
            c"1",
            c"shuffle32x4[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            465
        );
        expect_eq!(
            Ptr::to(&mut 2),
            shuffle32x4[2].p(),
            i32,
            u8,
            c"2",
            c"shuffle32x4[2]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            466
        );
        expect_eq!(
            Ptr::to(&mut 3),
            shuffle32x4[3].p(),
            i32,
            u8,
            c"3",
            c"shuffle32x4[3]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            467
        );
        expect_true!(
            SimdShuffleTest::try_match32x4_one_lane_swizzle(shuffle32x4.p().cast(), from.p(), to.p()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x4OneLaneSwizzle(shuffle32x4, &from, &to)",
            468
        );
        expect_eq!(
            from.p(),
            Ptr::to(&mut 3),
            u8,
            i32,
            c"from",
            c"3",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            469
        );
        expect_eq!(
            to.p(),
            Ptr::to(&mut 0),
            u8,
            i32,
            c"to",
            c"0",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            470
        );
        // high
        let mut high_one =
            array::<u8, 16> { __elems: [16, 17, 18, 19, 20, 21, 22, 23, 20, 21, 22, 23, 28, 29, 30, 31] };
        expect_true!(
            SimdShuffleTest::try_match32x4_shuffle(high_one.p(), shuffle32x4.p().cast()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x4Shuffle(high_one, shuffle32x4)",
            475
        );
        expect_eq!(
            Ptr::to(&mut 4),
            shuffle32x4[0].p(),
            i32,
            u8,
            c"4",
            c"shuffle32x4[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            476
        );
        expect_eq!(
            Ptr::to(&mut 5),
            shuffle32x4[1].p(),
            i32,
            u8,
            c"5",
            c"shuffle32x4[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            477
        );
        expect_eq!(
            Ptr::to(&mut 5),
            shuffle32x4[2].p(),
            i32,
            u8,
            c"5",
            c"shuffle32x4[2]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            478
        );
        expect_eq!(
            Ptr::to(&mut 7),
            shuffle32x4[3].p(),
            i32,
            u8,
            c"7",
            c"shuffle32x4[3]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            479
        );
        let mut needs_swap = false;
        let mut is_swizzle = false;
        SimdShuffleTest::canonicalize_shuffle(false, high_one.p(), needs_swap.p(), is_swizzle.p());
        expect_true!(needs_swap, c"../../test/unittests/compiler/simd-shuffle-unittest.cc", c"needs_swap", 484);
        expect_true!(is_swizzle, c"../../test/unittests/compiler/simd-shuffle-unittest.cc", c"is_swizzle", 485);
        expect_true!(
            SimdShuffleTest::try_match32x4_shuffle(high_one.p(), shuffle32x4.p().cast()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x4Shuffle(high_one, shuffle32x4)",
            486
        );
        expect_true!(
            SimdShuffleTest::try_match32x4_one_lane_swizzle(shuffle32x4.p().cast(), from.p(), to.p()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch32x4OneLaneSwizzle(shuffle32x4, &from, &to)",
            487
        );
        expect_eq!(
            from.p(),
            Ptr::to(&mut 1),
            u8,
            i32,
            c"from",
            c"1",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            488
        );
        expect_eq_2!(
            to.p(),
            Ptr::to(&mut 2),
            u8,
            i32,
            c"to",
            c"2",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            489
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH32X4_ONE_LANE_SWIZZLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match32x4_one_lane_swizzle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH32X4_ONE_LANE_SWIZZLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryMatch32x4OneLaneSwizzle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 456)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 456), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 456), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatch32x4OneLaneSwizzleTest>(TestFactoryImpl::<SimdShuffleTestTryMatch32x4OneLaneSwizzleTest>::new_simd_shuffle_test_try_match32x4_one_lane_swizzle_test())).0).release().cast())
    };
}

impl SimdShuffleTestTryMatch32x4OneLaneSwizzleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH32X4_ONE_LANE_SWIZZLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatch32x4OneLaneSwizzleTestVtable {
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
pub struct SimdShuffleTestTryMatch16x1ShuffleTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatch16x1ShuffleTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatch16x1ShuffleTest {
    pub unsafe fn test_body(&self) {
        let mut shuffle16x1: u8 = 0;
        // Match if each group of 2 bytes is from the same 16 bit lane.
        expect_true!(
            SimdShuffleTest::try_match16x1_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x1.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x1Shuffle({{12, 13}}, &shuffle16x1)",
            495
        );
        expect_eq!(
            Ptr::to(&mut 6),
            shuffle16x1.p(),
            i32,
            u8,
            c"6",
            c"shuffle16x1",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            496
        );
        expect_true!(
            SimdShuffleTest::try_match16x1_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [26, 27, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x1.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x1Shuffle({{26, 27}}, &shuffle16x1)",
            497
        );
        expect_eq!(
            Ptr::to(&mut 13),
            shuffle16x1.p(),
            i32,
            u8,
            c"13",
            c"shuffle16x1",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            498
        );
        // Bytes must be in order in the 16 bit lane.
        expect_false!(
            SimdShuffleTest::try_match16x1_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x1.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x1Shuffle({{1, 2}}, &shuffle16x1)",
            501
        );
        // Each group must start with the first byte in the 16 bit lane.
        expect_false_2!(
            SimdShuffleTest::try_match16x1_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [25, 26, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x1.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x1Shuffle({{25, 26}}, &shuffle16x1)",
            503
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH16X1_SHUFFLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match16x1_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH16X1_SHUFFLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryMatch16x1Shuffle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 492)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 492), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 492), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatch16x1ShuffleTest>(TestFactoryImpl::<SimdShuffleTestTryMatch16x1ShuffleTest>::new_simd_shuffle_test_try_match16x1_shuffle_test())).0).release().cast())
    };
}

impl SimdShuffleTestTryMatch16x1ShuffleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH16X1_SHUFFLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatch16x1ShuffleTestVtable {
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
pub struct SimdShuffleTestTryMatch16x2ShuffleTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatch16x2ShuffleTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatch16x2ShuffleTest {
    pub unsafe fn test_body(&self) {
        let mut shuffle16x2 = rt::room!([u8; 2]);
        // Match if each group of 2 bytes is from the same 16 bit lane.
        expect_true!(
            SimdShuffleTest::try_match16x2_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 30, 31, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x2.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x2Shuffle({{12, 13, 30, 31}}, shuffle16x2)",
            509
        );
        expect_eq!(
            Ptr::to(&mut 6),
            shuffle16x2[0].p(),
            i32,
            u8,
            c"6",
            c"shuffle16x2[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            510
        );
        expect_eq!(
            Ptr::to(&mut 15),
            shuffle16x2[1].p(),
            i32,
            u8,
            c"15",
            c"shuffle16x2[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            511
        );
        expect_true!(
            SimdShuffleTest::try_match16x2_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [8, 9, 26, 27, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x2.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x2Shuffle({{8, 9, 26, 27}}, shuffle16x2)",
            512
        );
        expect_eq!(
            Ptr::to(&mut 4),
            shuffle16x2[0].p(),
            i32,
            u8,
            c"4",
            c"shuffle16x2[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            513
        );
        expect_eq!(
            Ptr::to(&mut 13),
            shuffle16x2[1].p(),
            i32,
            u8,
            c"13",
            c"shuffle16x2[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            514
        );
        expect_true!(
            SimdShuffleTest::try_match16x2_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [4, 5, 22, 23, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x2.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x2Shuffle({{4, 5, 22, 23}}, shuffle16x2)",
            516
        );
        expect_eq!(
            Ptr::to(&mut 2),
            shuffle16x2[0].p(),
            i32,
            u8,
            c"2",
            c"shuffle16x2[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            517
        );
        expect_eq!(
            Ptr::to(&mut 11),
            shuffle16x2[1].p(),
            i32,
            u8,
            c"11",
            c"shuffle16x2[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            518
        );
        expect_true!(
            SimdShuffleTest::try_match16x2_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [16, 17, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x2.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x2Shuffle({{16, 17, 2, 3}}, shuffle16x2)",
            519
        );
        expect_eq!(
            Ptr::to(&mut 8),
            shuffle16x2[0].p(),
            i32,
            u8,
            c"8",
            c"shuffle16x2[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            520
        );
        expect_eq!(
            Ptr::to(&mut 1),
            shuffle16x2[1].p(),
            i32,
            u8,
            c"1",
            c"shuffle16x2[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            521
        );
        // Bytes must be in order in the 16 bit lane.
        expect_false!(
            SimdShuffleTest::try_match16x2_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 11, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x2.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x2Shuffle({{12, 13, 11, 11}}, shuffle16x2)",
            524
        );
        // Each group must start with the first byte in the 16 bit lane.
        expect_false_2!(
            SimdShuffleTest::try_match16x2_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [1, 0, 3, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x2.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x2Shuffle({{1, 0, 3, 2}}, shuffle16x2)",
            526
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH16X2_SHUFFLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match16x2_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH16X2_SHUFFLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryMatch16x2Shuffle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 506)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 506), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 506), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatch16x2ShuffleTest>(TestFactoryImpl::<SimdShuffleTestTryMatch16x2ShuffleTest>::new_simd_shuffle_test_try_match16x2_shuffle_test())).0).release().cast())
    };
}

impl SimdShuffleTestTryMatch16x2ShuffleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH16X2_SHUFFLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatch16x2ShuffleTestVtable {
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
pub struct SimdShuffleTestTryMatch16x4ShuffleTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatch16x4ShuffleTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatch16x4ShuffleTest {
    pub unsafe fn test_body(&self) {
        let mut shuffle16x4 = rt::room!([u8; 4]);
        // Match if each group of 2 bytes is from the same 16 bit lane.
        expect_true!(
            SimdShuffleTest::try_match16x4_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 30, 31, 8, 9, 26, 27, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x4.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x4Shuffle({{12, 13, 30, 31, 8, 9, 26, 27}}, shuffle16x4)",
            533
        );
        expect_eq!(
            Ptr::to(&mut 6),
            shuffle16x4[0].p(),
            i32,
            u8,
            c"6",
            c"shuffle16x4[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            534
        );
        expect_eq!(
            Ptr::to(&mut 15),
            shuffle16x4[1].p(),
            i32,
            u8,
            c"15",
            c"shuffle16x4[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            535
        );
        expect_eq!(
            Ptr::to(&mut 4),
            shuffle16x4[2].p(),
            i32,
            u8,
            c"4",
            c"shuffle16x4[2]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            536
        );
        expect_eq!(
            Ptr::to(&mut 13),
            shuffle16x4[3].p(),
            i32,
            u8,
            c"13",
            c"shuffle16x4[3]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            537
        );
        expect_true!(
            SimdShuffleTest::try_match16x4_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [4, 5, 22, 23, 16, 17, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x4.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x4Shuffle({{4, 5, 22, 23, 16, 17, 2, 3}}, shuffle16x4)",
            539
        );
        expect_eq!(
            Ptr::to(&mut 2),
            shuffle16x4[0].p(),
            i32,
            u8,
            c"2",
            c"shuffle16x4[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            540
        );
        expect_eq!(
            Ptr::to(&mut 11),
            shuffle16x4[1].p(),
            i32,
            u8,
            c"11",
            c"shuffle16x4[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            541
        );
        expect_eq!(
            Ptr::to(&mut 8),
            shuffle16x4[2].p(),
            i32,
            u8,
            c"8",
            c"shuffle16x4[2]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            542
        );
        expect_eq!(
            Ptr::to(&mut 1),
            shuffle16x4[3].p(),
            i32,
            u8,
            c"1",
            c"shuffle16x4[3]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            543
        );
        // Bytes must be in order in the 16 bit lane.
        expect_false!(
            SimdShuffleTest::try_match16x4_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 30, 30, 8, 9, 26, 27, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x4.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x4Shuffle({{12, 13, 30, 30, 8, 9, 26, 27}}, shuffle16x4)",
            547
        );
        // Each group must start with the first byte in the 16 bit lane.
        expect_false_2!(
            SimdShuffleTest::try_match16x4_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 31, 30, 8, 9, 26, 27, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle16x4.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x4Shuffle({{12, 13, 31, 30, 8, 9, 26, 27}}, shuffle16x4)",
            550
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH16X4_SHUFFLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match16x4_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH16X4_SHUFFLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryMatch16x4Shuffle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 529)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 529), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 529), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatch16x4ShuffleTest>(TestFactoryImpl::<SimdShuffleTestTryMatch16x4ShuffleTest>::new_simd_shuffle_test_try_match16x4_shuffle_test())).0).release().cast())
    };
}

impl SimdShuffleTestTryMatch16x4ShuffleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH16X4_SHUFFLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatch16x4ShuffleTestVtable {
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
pub struct SimdShuffleTestTryMatch16x8ShuffleTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatch16x8ShuffleTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatch16x8ShuffleTest {
    pub unsafe fn test_body(&self) {
        rt::local!(shuffle16x8, [u8; 8]);
        // Match if each group of 2 bytes is from the same 16 bit lane.
        expect_true!(
            SimdShuffleTest::try_match16x8_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 30, 31, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3] }),
                shuffle16x8.cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x8Shuffle( {{12, 13, 30, 31, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3}}, shuffle16x8)",
            558
        );
        expect_eq!(
            Ptr::to(&mut 6),
            shuffle16x8[0].p(),
            i32,
            u8,
            c"6",
            c"shuffle16x8[0]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            559
        );
        expect_eq!(
            Ptr::to(&mut 15),
            shuffle16x8[1].p(),
            i32,
            u8,
            c"15",
            c"shuffle16x8[1]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            560
        );
        expect_eq!(
            Ptr::to(&mut 4),
            shuffle16x8[2].p(),
            i32,
            u8,
            c"4",
            c"shuffle16x8[2]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            561
        );
        expect_eq!(
            Ptr::to(&mut 13),
            shuffle16x8[3].p(),
            i32,
            u8,
            c"13",
            c"shuffle16x8[3]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            562
        );
        expect_eq!(
            Ptr::to(&mut 2),
            shuffle16x8[4].p(),
            i32,
            u8,
            c"2",
            c"shuffle16x8[4]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            563
        );
        expect_eq!(
            Ptr::to(&mut 11),
            shuffle16x8[5].p(),
            i32,
            u8,
            c"11",
            c"shuffle16x8[5]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            564
        );
        expect_eq!(
            Ptr::to(&mut 8),
            shuffle16x8[6].p(),
            i32,
            u8,
            c"8",
            c"shuffle16x8[6]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            565
        );
        expect_eq!(
            Ptr::to(&mut 1),
            shuffle16x8[7].p(),
            i32,
            u8,
            c"1",
            c"shuffle16x8[7]",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            566
        );
        // Bytes must be in order in the 16 bit lane.
        expect_false!(
            SimdShuffleTest::try_match16x8_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 30, 30, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3] }),
                shuffle16x8.cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x8Shuffle( {{12, 13, 30, 30, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3}}, shuffle16x8)",
            570
        );
        // Each group must start with the first byte in the 16 bit lane.
        expect_false_2!(
            SimdShuffleTest::try_match16x8_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [12, 13, 31, 30, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3] }),
                shuffle16x8.cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch16x8Shuffle( {{12, 13, 31, 30, 8, 9, 26, 27, 4, 5, 22, 23, 16, 17, 2, 3}}, shuffle16x8)",
            574
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH16X8_SHUFFLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match16x8_shuffle_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH16X8_SHUFFLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryMatch16x8Shuffle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 553)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 553), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 553), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatch16x8ShuffleTest>(TestFactoryImpl::<SimdShuffleTestTryMatch16x8ShuffleTest>::new_simd_shuffle_test_try_match16x8_shuffle_test())).0).release().cast())
    };
}

impl SimdShuffleTestTryMatch16x8ShuffleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH16X8_SHUFFLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatch16x8ShuffleTestVtable {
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
pub struct SimdShuffleTestTryMatchBlendTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatchBlendTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatchBlendTest {
    pub unsafe fn test_body(&self) {
        // Match if each byte remains in place.
        expect_true!(
            SimdShuffleTest::try_match_blend(Ptr::to(&mut array::<u8, 16> {
                __elems: [0, 17, 2, 19, 4, 21, 6, 23, 8, 25, 10, 27, 12, 29, 14, 31]
            })),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchBlend( {{0, 17, 2, 19, 4, 21, 6, 23, 8, 25, 10, 27, 12, 29, 14, 31}})",
            580
        );
        // Identity is a blend.
        expect_true!(
            SimdShuffleTest::try_match_blend(Ptr::to(&mut array::<u8, 16> {
                __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
            })),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchBlend({{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15}})",
            583
        );
        // Even one lane out of place is not a blend.
        expect_false_2!(
            SimdShuffleTest::try_match_blend(Ptr::to(&mut array::<u8, 16> {
                __elems: [1, 17, 2, 19, 4, 21, 6, 23, 8, 25, 10, 27, 12, 29, 14, 31]
            })),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchBlend( {{1, 17, 2, 19, 4, 21, 6, 23, 8, 25, 10, 27, 12, 29, 14, 31}})",
            586
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_BLEND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match_blend_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH_BLEND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TryMatchBlend".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    577,
                ))
                .0,
            ),
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                577,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                577,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatchBlendTest>(
                    TestFactoryImpl::<SimdShuffleTestTryMatchBlendTest>::new_simd_shuffle_test_try_match_blend_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SimdShuffleTestTryMatchBlendTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH_BLEND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatchBlendTestVtable {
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
pub struct SimdShuffleTestPairwiseReduceTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestPairwiseReduceTest, base: SimdShuffleTest);

impl SimdShuffleTestPairwiseReduceTest {
    pub unsafe fn test_body(&self) {
        let mut shuffle64x2 = rt::room!([u8; 2]);
        expect_true!(
            SimdShuffleTest::try_match64x2_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7] }),
                shuffle64x2.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch64x2Shuffle( {{8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7}}, shuffle64x2)",
            592
        );
        expect_true!(
            SimdShuffle::try_match64x2_reduce(shuffle64x2.p().cast()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"SimdShuffle::TryMatch64x2Reduce(shuffle64x2)",
            593
        );
        expect_true_2!(
            SimdShuffle::try_match32x4_pairwise_reduce(PAIRWISE_32X4.p().cast(), PAIRWISE_32X2.p().cast()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"SimdShuffle::TryMatch32x4PairwiseReduce(pairwise_32x4, pairwise_32x2)",
            600
        );
    }
}

pub static SIMD_SHUFFLE_TEST_PAIRWISE_REDUCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_pairwise_reduce_test_test_info() {
    *SIMD_SHUFFLE_TEST_PAIRWISE_REDUCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PairwiseReduce".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    589,
                ))
                .0,
            ),
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                589,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                589,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestPairwiseReduceTest>(
                    TestFactoryImpl::<SimdShuffleTestPairwiseReduceTest>::new_simd_shuffle_test_pairwise_reduce_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static PAIRWISE_32X4: rt::Const<[u8; 16]> = rt::Const::new([4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 0, 1, 2, 3]);

pub static PAIRWISE_32X2: rt::Const<[u8; 16]> = rt::Const::new([8, 9, 10, 11, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3]);

impl SimdShuffleTestPairwiseReduceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_PAIRWISE_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestPairwiseReduceTestVtable {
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
pub struct SimdShuffleTestUpperToLowerReduceTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestUpperToLowerReduceTest, base: SimdShuffleTest);

impl SimdShuffleTestUpperToLowerReduceTest {
    pub unsafe fn test_body(&self) {
        expect_true!(
            SimdShuffle::try_match32x4_upper_to_lower_reduce(
                UPPER_TO_LOWER_32X4.p().cast(),
                UPPER_TO_LOWER_32X2.p().cast()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"SimdShuffle::TryMatch32x4UpperToLowerReduce(upper_to_lower_32x4, upper_to_lower_32x2)",
            609
        );
        expect_true!(SimdShuffle::try_match16x8_upper_to_lower_reduce(UPPER_TO_LOWER_16X8.p().cast(), UPPER_TO_LOWER_16X4.p().cast(), UPPER_TO_LOWER_16X2.p().cast()), c"../../test/unittests/compiler/simd-shuffle-unittest.cc", c"SimdShuffle::TryMatch16x8UpperToLowerReduce( upper_to_lower_16x8, upper_to_lower_16x4, upper_to_lower_16x2)", 618);
        expect_true_2!(SimdShuffle::try_match8x16_upper_to_lower_reduce(UPPER_TO_LOWER_8X16.p().cast(), UPPER_TO_LOWER_8X8.p().cast(), UPPER_TO_LOWER_8X4.p().cast(), UPPER_TO_LOWER_8X2.p().cast()), c"../../test/unittests/compiler/simd-shuffle-unittest.cc", c"SimdShuffle::TryMatch8x16UpperToLowerReduce( upper_to_lower_8x16, upper_to_lower_8x8, upper_to_lower_8x4, upper_to_lower_8x2)", 630);
    }
}

pub static SIMD_SHUFFLE_TEST_UPPER_TO_LOWER_REDUCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_upper_to_lower_reduce_test_test_info() {
    *SIMD_SHUFFLE_TEST_UPPER_TO_LOWER_REDUCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"UpperToLowerReduce".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 603)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 603), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 603), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestUpperToLowerReduceTest>(TestFactoryImpl::<SimdShuffleTestUpperToLowerReduceTest>::new_simd_shuffle_test_upper_to_lower_reduce_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_UPPER_TO_LOWER_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestUpperToLowerReduceTestVtable {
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
pub struct SimdShuffleTestShuffle64x1Test {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestShuffle64x1Test, base: SimdShuffleTest);

impl SimdShuffleTestShuffle64x1Test {
    pub unsafe fn test_body(&self) {
        let mut shuffle64x1: u8 = 0;
        expect_true!(
            SimdShuffleTest::try_match64x1_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [24, 25, 26, 27, 28, 29, 30, 31, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle64x1.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch64x1Shuffle({{24, 25, 26, 27, 28, 29, 30, 31}}, &shuffle64x1)",
            636
        );
        expect_eq!(
            Ptr::to(&mut 3),
            shuffle64x1.p(),
            i32,
            u8,
            c"3",
            c"shuffle64x1",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            637
        );
        expect_true!(
            SimdShuffleTest::try_match64x1_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [8, 9, 10, 11, 12, 13, 14, 15, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle64x1.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch64x1Shuffle({{8, 9, 10, 11, 12, 13, 14, 15}}, &shuffle64x1)",
            639
        );
        expect_eq!(
            Ptr::to(&mut 1),
            shuffle64x1.p(),
            i32,
            u8,
            c"1",
            c"shuffle64x1",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            640
        );
        expect_false_2!(
            SimdShuffleTest::try_match64x1_shuffle(
                Ptr::to(&mut array::<u8, 16> { __elems: [1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 0, 0, 0, 0, 0, 0] }),
                shuffle64x1.p()
            ),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatch64x1Shuffle({{1, 2, 3, 4, 5, 6, 7, 8}}, &shuffle64x1)",
            642
        );
    }
}

pub static SIMD_SHUFFLE_TEST_SHUFFLE64X1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_shuffle64x1_test_test_info() {
    *SIMD_SHUFFLE_TEST_SHUFFLE64X1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Shuffle64x1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    633,
                ))
                .0,
            ),
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                633,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                633,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestShuffle64x1Test>(
                    TestFactoryImpl::<SimdShuffleTestShuffle64x1Test>::new_simd_shuffle_test_shuffle64x1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SimdShuffleTestShuffle64x1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_SHUFFLE64X1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SimdShuffleTestShuffle64x1TestVtable {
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
pub struct SimdShuffleTestShuffle64x2Test {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestShuffle64x2Test, base: SimdShuffleTest);

impl SimdShuffleTestShuffle64x2Test {
    pub unsafe fn test_body(&self) {
        rt::local!(shuffle64x2, array<u8, 8>);
        expect_true!(
            SimdShuffle::try_match64x2_shuffle(IDENTITY_64X2.p().cast(), shuffle64x2.data_mut()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"SimdShuffle::TryMatch64x2Shuffle(identity_64x2, shuffle64x2.data())",
            650
        );
        expect_eq!(
            shuffle64x2.index_mut(0),
            Ptr::to(&mut 0),
            u8,
            i32,
            c"shuffle64x2[0]",
            c"0",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            651
        );
        expect_eq!(
            shuffle64x2.index_mut(1),
            Ptr::to(&mut 1),
            u8,
            i32,
            c"shuffle64x2[1]",
            c"1",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            652
        );
        expect_true!(
            SimdShuffle::try_match64x2_shuffle(SHUFFLE_1_3.p().cast(), shuffle64x2.data_mut()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"SimdShuffle::TryMatch64x2Shuffle(shuffle_1_3, shuffle64x2.data())",
            657
        );
        expect_eq!(
            shuffle64x2.index_mut(0),
            Ptr::to(&mut 1),
            u8,
            i32,
            c"shuffle64x2[0]",
            c"1",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            658
        );
        expect_eq!(
            shuffle64x2.index_mut(1),
            Ptr::to(&mut 3),
            u8,
            i32,
            c"shuffle64x2[1]",
            c"3",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            659
        );
        expect_true!(
            SimdShuffle::try_match64x2_shuffle(REV_64X2.p().cast(), shuffle64x2.data_mut()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"SimdShuffle::TryMatch64x2Shuffle(rev_64x2, shuffle64x2.data())",
            663
        );
        expect_eq!(
            shuffle64x2.index_mut(0),
            Ptr::to(&mut 1),
            u8,
            i32,
            c"shuffle64x2[0]",
            c"1",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            664
        );
        expect_eq!(
            shuffle64x2.index_mut(1),
            Ptr::to(&mut 0),
            u8,
            i32,
            c"shuffle64x2[1]",
            c"0",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            665
        );
        expect_true!(
            SimdShuffle::try_match64x2_shuffle(DUP0_64X2.p().cast(), shuffle64x2.data_mut()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"SimdShuffle::TryMatch64x2Shuffle(dup0_64x2, shuffle64x2.data())",
            669
        );
        expect_eq!(
            shuffle64x2.index_mut(0),
            Ptr::to(&mut 0),
            u8,
            i32,
            c"shuffle64x2[0]",
            c"0",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            670
        );
        expect_eq!(
            shuffle64x2.index_mut(1),
            Ptr::to(&mut 0),
            u8,
            i32,
            c"shuffle64x2[1]",
            c"0",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            671
        );
        expect_true!(
            SimdShuffle::try_match64x2_shuffle(DUP1_64X2.p().cast(), shuffle64x2.data_mut()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"SimdShuffle::TryMatch64x2Shuffle(dup1_64x2, shuffle64x2.data())",
            675
        );
        expect_eq!(
            shuffle64x2.index_mut(0),
            Ptr::to(&mut 1),
            u8,
            i32,
            c"shuffle64x2[0]",
            c"1",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            676
        );
        expect_eq_2!(
            shuffle64x2.index_mut(1),
            Ptr::to(&mut 1),
            u8,
            i32,
            c"shuffle64x2[1]",
            c"1",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            677
        );
    }
}

pub static SIMD_SHUFFLE_TEST_SHUFFLE64X2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_shuffle64x2_test_test_info() {
    *SIMD_SHUFFLE_TEST_SHUFFLE64X2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Shuffle64x2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    645,
                ))
                .0,
            ),
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                645,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                645,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestShuffle64x2Test>(
                    TestFactoryImpl::<SimdShuffleTestShuffle64x2Test>::new_simd_shuffle_test_shuffle64x2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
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
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_SHUFFLE64X2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SimdShuffleTestShuffle64x2TestVtable {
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
pub struct SimdShuffleTestCanonicalMatchersTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestCanonicalMatchersTest, base: SimdShuffleTest);

impl SimdShuffleTestCanonicalMatchersTest {
    pub unsafe fn test_body(&self) {
        let begin = TEST_SHUFFLES.p().begin();
        let end = TEST_SHUFFLES.p().end();
        while !eq_wrap_iter(begin, end) {
            {
                let parts = begin.deref();
                let canonical = parts.first.p();
                let shuffle = parts.second.p();
                expect_eq_2!(
                    canonical,
                    Ptr::to(&mut SimdShuffle::try_match_canonical(shuffle)),
                    CanonicalShuffle,
                    CanonicalShuffle,
                    c"canonical",
                    c"SimdShuffle::TryMatchCanonical(shuffle)",
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
                    750
                );
            }
            begin.inc();
        }
    }
}

pub static SIMD_SHUFFLE_TEST_CANONICAL_MATCHERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_canonical_matchers_test_test_info() {
    *SIMD_SHUFFLE_TEST_CANONICAL_MATCHERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"CanonicalMatchers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 680)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 680), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 680), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestCanonicalMatchersTest>(TestFactoryImpl::<SimdShuffleTestCanonicalMatchersTest>::new_simd_shuffle_test_canonical_matchers_test())).0).release().cast())
    };
}

pub static TEST_SHUFFLES: rt::Const<array_31> = rt::Const::new(array_31 {
    __elems: [
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::Identity,
            second: array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::Unknown,
            second: array::<u8, 16> { __elems: [0, 1, 2, 3, 16, 17, 18, 19, 16, 17, 18, 19, 20, 21, 22, 23] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S64x2ReverseBytes,
            second: array::<u8, 16> { __elems: [7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10, 9, 8] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S64x2Reverse,
            second: array::<u8, 16> { __elems: [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S64x2Even,
            second: array::<u8, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S64x2Odd,
            second: array::<u8, 16> { __elems: [8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 28, 29, 30, 31] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S32x4ReverseBytes,
            second: array::<u8, 16> { __elems: [3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S32x4Reverse,
            second: array::<u8, 16> { __elems: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S32x4InterleaveLowHalves,
            second: array::<u8, 16> { __elems: [0, 1, 2, 3, 16, 17, 18, 19, 4, 5, 6, 7, 20, 21, 22, 23] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S32x4InterleaveHighHalves,
            second: array::<u8, 16> { __elems: [8, 9, 10, 11, 24, 25, 26, 27, 12, 13, 14, 15, 28, 29, 30, 31] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S32x4Even,
            second: array::<u8, 16> { __elems: [0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S32x4Odd,
            second: array::<u8, 16> { __elems: [4, 5, 6, 7, 12, 13, 14, 15, 20, 21, 22, 23, 28, 29, 30, 31] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S32x4TransposeEven,
            second: array::<u8, 16> { __elems: [0, 1, 2, 3, 16, 17, 18, 19, 8, 9, 10, 11, 24, 25, 26, 27] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S32x4TransposeOdd,
            second: array::<u8, 16> { __elems: [4, 5, 6, 7, 20, 21, 22, 23, 12, 13, 14, 15, 28, 29, 30, 31] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S16x8ReverseBytes,
            second: array::<u8, 16> { __elems: [1, 0, 3, 2, 5, 4, 7, 6, 9, 8, 11, 10, 13, 12, 15, 14] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S16x8InterleaveLowHalves,
            second: array::<u8, 16> { __elems: [0, 1, 16, 17, 2, 3, 18, 19, 4, 5, 20, 21, 6, 7, 22, 23] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S16x8InterleaveHighHalves,
            second: array::<u8, 16> { __elems: [8, 9, 24, 25, 10, 11, 26, 27, 12, 13, 28, 29, 14, 15, 30, 31] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S16x8Even,
            second: array::<u8, 16> { __elems: [0, 1, 4, 5, 8, 9, 12, 13, 16, 17, 20, 21, 24, 25, 28, 29] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S16x8Odd,
            second: array::<u8, 16> { __elems: [2, 3, 6, 7, 10, 11, 14, 15, 18, 19, 22, 23, 26, 27, 30, 31] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S16x8TransposeEven,
            second: array::<u8, 16> { __elems: [0, 1, 16, 17, 4, 5, 20, 21, 8, 9, 24, 25, 12, 13, 28, 29] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S16x8TransposeOdd,
            second: array::<u8, 16> { __elems: [2, 3, 18, 19, 6, 7, 22, 23, 10, 11, 26, 27, 14, 15, 30, 31] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S16x8TopBottomInterleave,
            second: array::<u8, 16> { __elems: [0, 1, 8, 9, 2, 3, 10, 11, 4, 5, 12, 13, 6, 7, 14, 15] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S8x16InterleaveLowHalves,
            second: array::<u8, 16> { __elems: [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S8x16InterleaveHighHalves,
            second: array::<u8, 16> { __elems: [8, 24, 9, 25, 10, 26, 11, 27, 12, 28, 13, 29, 14, 30, 15, 31] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S8x16Even,
            second: array::<u8, 16> { __elems: [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S8x16Odd,
            second: array::<u8, 16> { __elems: [1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S8x16TransposeEven,
            second: array::<u8, 16> { __elems: [0, 16, 2, 18, 4, 20, 6, 22, 8, 24, 10, 26, 12, 28, 14, 30] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S8x16TransposeOdd,
            second: array::<u8, 16> { __elems: [1, 17, 3, 19, 5, 21, 7, 23, 9, 25, 11, 27, 13, 29, 15, 31] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S32x2Reverse,
            second: array::<u8, 16> { __elems: [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S16x4Reverse,
            second: array::<u8, 16> { __elems: [6, 7, 4, 5, 2, 3, 0, 1, 14, 15, 12, 13, 10, 11, 8, 9] },
        },
        pair::<CanonicalShuffle, array<u8, 16>> {
            first: CanonicalShuffle::S16x2Reverse,
            second: array::<u8, 16> { __elems: [2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13] },
        },
    ],
});

impl SimdShuffleTestCanonicalMatchersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_CANONICAL_MATCHERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestCanonicalMatchersTestVtable {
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
pub struct SimdShuffleTestCanonicalHalfSizeMatchersTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestCanonicalHalfSizeMatchersTest, base: SimdShuffleTest);

impl SimdShuffleTestCanonicalHalfSizeMatchersTest {
    pub unsafe fn test_body(&self) {
        for pair in rt::each(TEST_HALF_SHUFFLES.p().begin().__i, TEST_HALF_SHUFFLES.p().end().__i) {
            expect_eq_2!(
                pair.first.p(),
                Ptr::to(&mut SimdShuffle::try_match_canonical_2(pair.second.p())),
                CanonicalShuffle,
                CanonicalShuffle,
                c"pair.first",
                c"SimdShuffle::TryMatchCanonical(pair.second)",
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
                804
            );
        }
    }
}

pub static SIMD_SHUFFLE_TEST_CANONICAL_HALF_SIZE_MATCHERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_canonical_half_size_matchers_test_test_info() {
    *SIMD_SHUFFLE_TEST_CANONICAL_HALF_SIZE_MATCHERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"CanonicalHalfSizeMatchers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 754)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 754), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 754), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestCanonicalHalfSizeMatchersTest>(TestFactoryImpl::<SimdShuffleTestCanonicalHalfSizeMatchersTest>::new_simd_shuffle_test_canonical_half_size_matchers_test())).0).release().cast())
    };
}

pub static TEST_HALF_SHUFFLES: rt::Const<array_34> = rt::Const::new(array_34 {
    __elems: [
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::Identity,
            second: array::<u8, 8> { __elems: [0, 1, 2, 3, 4, 5, 6, 7] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::Unknown,
            second: array::<u8, 8> { __elems: [24, 25, 26, 27, 28, 29, 30, 31] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::Unknown,
            second: array::<u8, 8> { __elems: [0, 3, 16, 17, 19, 16, 21, 23] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S64x2Odd,
            second: array::<u8, 8> { __elems: [8, 9, 10, 11, 12, 13, 14, 15] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S64x2ReverseBytes,
            second: array::<u8, 8> { __elems: [7, 6, 5, 4, 3, 2, 1, 0] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S32x4Even,
            second: array::<u8, 8> { __elems: [0, 1, 2, 3, 8, 9, 10, 11] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S32x4Odd,
            second: array::<u8, 8> { __elems: [4, 5, 6, 7, 12, 13, 14, 15] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S32x4InterleaveLowHalves,
            second: array::<u8, 8> { __elems: [0, 1, 2, 3, 16, 17, 18, 19] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S32x4InterleaveHighHalves,
            second: array::<u8, 8> { __elems: [8, 9, 10, 11, 24, 25, 26, 27] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S32x4TransposeOdd,
            second: array::<u8, 8> { __elems: [4, 5, 6, 7, 20, 21, 22, 23] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S32x4ReverseBytes,
            second: array::<u8, 8> { __elems: [3, 2, 1, 0, 7, 6, 5, 4] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S32x4Reverse,
            second: array::<u8, 8> { __elems: [12, 13, 14, 15, 8, 9, 10, 11] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S32x2Reverse,
            second: array::<u8, 8> { __elems: [4, 5, 6, 7, 0, 1, 2, 3] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S16x4Even,
            second: array::<u8, 8> { __elems: [0, 1, 4, 5, 16, 17, 20, 21] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S16x4Odd,
            second: array::<u8, 8> { __elems: [2, 3, 6, 7, 18, 19, 22, 23] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S16x8Even,
            second: array::<u8, 8> { __elems: [0, 1, 4, 5, 8, 9, 12, 13] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S16x8Odd,
            second: array::<u8, 8> { __elems: [2, 3, 6, 7, 10, 11, 14, 15] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S16x8InterleaveLowHalves,
            second: array::<u8, 8> { __elems: [0, 1, 16, 17, 2, 3, 18, 19] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S16x8InterleaveHighHalves,
            second: array::<u8, 8> { __elems: [8, 9, 24, 25, 10, 11, 26, 27] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S16x4InterleaveHighHalves,
            second: array::<u8, 8> { __elems: [4, 5, 20, 21, 6, 7, 22, 23] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S16x8TransposeEven,
            second: array::<u8, 8> { __elems: [0, 1, 16, 17, 4, 5, 20, 21] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S16x8TransposeOdd,
            second: array::<u8, 8> { __elems: [2, 3, 18, 19, 6, 7, 22, 23] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S16x8ReverseBytes,
            second: array::<u8, 8> { __elems: [1, 0, 3, 2, 5, 4, 7, 6] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S16x4Reverse,
            second: array::<u8, 8> { __elems: [6, 7, 4, 5, 2, 3, 0, 1] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S16x2Reverse,
            second: array::<u8, 8> { __elems: [2, 3, 0, 1, 6, 7, 4, 5] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S8x8Even,
            second: array::<u8, 8> { __elems: [0, 2, 4, 6, 16, 18, 20, 22] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S8x8Odd,
            second: array::<u8, 8> { __elems: [1, 3, 5, 7, 17, 19, 21, 23] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S8x16Even,
            second: array::<u8, 8> { __elems: [0, 2, 4, 6, 8, 10, 12, 14] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S8x16Odd,
            second: array::<u8, 8> { __elems: [1, 3, 5, 7, 9, 11, 13, 15] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S8x16InterleaveLowHalves,
            second: array::<u8, 8> { __elems: [0, 16, 1, 17, 2, 18, 3, 19] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S8x16InterleaveHighHalves,
            second: array::<u8, 8> { __elems: [8, 24, 9, 25, 10, 26, 11, 27] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S8x8InterleaveHighHalves,
            second: array::<u8, 8> { __elems: [4, 20, 5, 21, 6, 22, 7, 23] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S8x16TransposeEven,
            second: array::<u8, 8> { __elems: [0, 16, 2, 18, 4, 20, 6, 22] },
        },
        pair::<CanonicalShuffle, array<u8, 8>> {
            first: CanonicalShuffle::S8x16TransposeOdd,
            second: array::<u8, 8> { __elems: [1, 17, 3, 19, 5, 21, 7, 23] },
        },
    ],
});

impl SimdShuffleTestCanonicalHalfSizeMatchersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_CANONICAL_HALF_SIZE_MATCHERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestCanonicalHalfSizeMatchersTestVtable {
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
pub struct SimdShufflePackTestPackShuffle4Test {
    pub base: Test,
}

rt::derives!(SimdShufflePackTestPackShuffle4Test, base: Test);

impl SimdShufflePackTestPackShuffle4Test {
    pub unsafe fn test_body(&self) {
        let mut arr: [u8; 4] = [1, 2, 4, 8];
        expect_eq_2!(
            Ptr::to(&mut 9),
            Ptr::to(&mut SimdShuffle::pack_shuffle4(arr.p().cast())),
            i32,
            u8,
            c"0b00001001",
            c"SimdShuffle::PackShuffle4(arr)",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            810
        );
    }
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK_SHUFFLE4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_pack_test_pack_shuffle4_test_test_info() {
    *SIMD_SHUFFLE_PACK_TEST_PACK_SHUFFLE4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShufflePackTest".p(), rt::zeroed!(allocator<i8>))).0), c"PackShuffle4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 808)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 808), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 808), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShufflePackTestPackShuffle4Test>(TestFactoryImpl::<SimdShufflePackTestPackShuffle4Test>::new_simd_shuffle_pack_test_pack_shuffle4_test())).0).release().cast())
    };
}

impl SimdShufflePackTestPackShuffle4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_PACK_TEST_PACK_SHUFFLE4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShufflePackTestPackShuffle4TestVtable {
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
pub struct SimdShufflePackTestPackBlend8Test {
    pub base: Test,
}

rt::derives!(SimdShufflePackTestPackBlend8Test, base: Test);

impl SimdShufflePackTestPackBlend8Test {
    pub unsafe fn test_body(&self) {
        let mut arr: [u8; 8] = [0, 2, 4, 6, 8, 10, 12, 14];
        expect_eq_2!(
            Ptr::to(&mut 0b11110000),
            Ptr::to(&mut SimdShuffle::pack_blend8(arr.p().cast())),
            i32,
            u8,
            c"0b11110000",
            c"SimdShuffle::PackBlend8(arr)",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            815
        );
    }
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK_BLEND8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_pack_test_pack_blend8_test_test_info() {
    *SIMD_SHUFFLE_PACK_TEST_PACK_BLEND8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SimdShufflePackTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PackBlend8".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    813,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                813,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                813,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSimdShufflePackTestPackBlend8Test>(
                    TestFactoryImpl::<SimdShufflePackTestPackBlend8Test>::new_simd_shuffle_pack_test_pack_blend8_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SimdShufflePackTestPackBlend8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_PACK_TEST_PACK_BLEND8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShufflePackTestPackBlend8TestVtable {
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
pub struct SimdShufflePackTestPackBlend4Test {
    pub base: Test,
}

rt::derives!(SimdShufflePackTestPackBlend4Test, base: Test);

impl SimdShufflePackTestPackBlend4Test {
    pub unsafe fn test_body(&self) {
        let mut arr: [u8; 4] = [0, 2, 4, 6];
        expect_eq_2!(
            Ptr::to(&mut 0b11110000),
            Ptr::to(&mut SimdShuffle::pack_blend4(arr.p().cast())),
            i32,
            u8,
            c"0b11110000",
            c"SimdShuffle::PackBlend4(arr)",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            820
        );
    }
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK_BLEND4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_pack_test_pack_blend4_test_test_info() {
    *SIMD_SHUFFLE_PACK_TEST_PACK_BLEND4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SimdShufflePackTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PackBlend4".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    818,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                818,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                818,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSimdShufflePackTestPackBlend4Test>(
                    TestFactoryImpl::<SimdShufflePackTestPackBlend4Test>::new_simd_shuffle_pack_test_pack_blend4_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SimdShufflePackTestPackBlend4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_PACK_TEST_PACK_BLEND4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShufflePackTestPackBlend4TestVtable {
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
pub struct SimdShufflePackTestPack4LanesTest {
    pub base: Test,
}

rt::derives!(SimdShufflePackTestPack4LanesTest, base: Test);

impl SimdShufflePackTestPack4LanesTest {
    pub unsafe fn test_body(&self) {
        let mut arr: [u8; 4] = [1, 8, 0xa0, 0x7c];
        expect_eq_2!(
            Ptr::to(&mut 0x7ca00801),
            Ptr::to(&mut SimdShuffle::pack4_lanes(arr.p().cast())),
            i32,
            i32,
            c"0x7ca00801",
            c"SimdShuffle::Pack4Lanes(arr)",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            825
        );
    }
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK4_LANES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_pack_test_pack4_lanes_test_test_info() {
    *SIMD_SHUFFLE_PACK_TEST_PACK4_LANES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SimdShufflePackTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Pack4Lanes".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    823,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                823,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                823,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSimdShufflePackTestPack4LanesTest>(
                    TestFactoryImpl::<SimdShufflePackTestPack4LanesTest>::new_simd_shuffle_pack_test_pack4_lanes_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SimdShufflePackTestPack4LanesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_PACK_TEST_PACK4_LANES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShufflePackTestPack4LanesTestVtable {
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
pub struct SimdShufflePackTestPack16LanesTest {
    pub base: Test,
}

rt::derives!(SimdShufflePackTestPack16LanesTest, base: Test);

impl SimdShufflePackTestPack16LanesTest {
    pub unsafe fn test_body(&self) {
        let mut arr: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let mut imms: [u32; 4] = [0; 4];
        SimdShuffle::pack16_lanes(imms.p().cast(), arr.p().cast());
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_i32_i32(0x03020100, 0x07060504, 0x0b0a0908, 0x0f0e0d0c)).call_2::<[u32; 4], u32, (), 0>(c"imms".p(), imms.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                    833,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SIMD_SHUFFLE_PACK_TEST_PACK16_LANES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_pack_test_pack16_lanes_test_test_info() {
    *SIMD_SHUFFLE_PACK_TEST_PACK16_LANES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SimdShufflePackTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Pack16Lanes".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    828,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                828,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                828,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSimdShufflePackTestPack16LanesTest>(
                    TestFactoryImpl::<SimdShufflePackTestPack16LanesTest>::new_simd_shuffle_pack_test_pack16_lanes_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SimdShufflePackTestPack16LanesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_PACK_TEST_PACK16_LANES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShufflePackTestPack16LanesTestVtable {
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
pub struct SimdShuffleTestTryMatchVpshufdTest {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatchVpshufdTest, base: SimdShuffleTest);

impl SimdShuffleTestTryMatchVpshufdTest {
    pub unsafe fn test_body(&self) {
        rt::local!(shuffle32x8, [u8; 8]);
        expect_true!(SimdShuffleTest::try_match32x8_shuffle(Ptr::to(&mut array::<u8, 32> { __elems: [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 28, 29, 30, 31, 24, 25, 26, 27,
                20, 21, 22, 23, 16, 17, 18, 19] }), shuffle32x8.cast()), c"../../test/unittests/compiler/simd-shuffle-unittest.cc", c"TryMatch32x8Shuffle( {{12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3, 28, 29, 30, 31, 24, 25, 26, 27, 20, 21, 22, 23, 16, 17, 18, 19}}, shuffle32x8)", 842);
        expect_eq!(
            shuffle32x8[0].p(),
            Ptr::to(&mut 3),
            u8,
            i32,
            c"shuffle32x8[0]",
            c"3",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            844
        );
        expect_eq!(
            shuffle32x8[1].p(),
            Ptr::to(&mut 2),
            u8,
            i32,
            c"shuffle32x8[1]",
            c"2",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            845
        );
        expect_eq!(
            shuffle32x8[2].p(),
            Ptr::to(&mut 1),
            u8,
            i32,
            c"shuffle32x8[2]",
            c"1",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            846
        );
        expect_eq!(
            shuffle32x8[3].p(),
            Ptr::to(&mut 0),
            u8,
            i32,
            c"shuffle32x8[3]",
            c"0",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            847
        );
        expect_eq!(
            shuffle32x8[4].p(),
            Ptr::to(&mut 7),
            u8,
            i32,
            c"shuffle32x8[4]",
            c"7",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            848
        );
        expect_eq!(
            shuffle32x8[5].p(),
            Ptr::to(&mut 6),
            u8,
            i32,
            c"shuffle32x8[5]",
            c"6",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            849
        );
        expect_eq!(
            shuffle32x8[6].p(),
            Ptr::to(&mut 5),
            u8,
            i32,
            c"shuffle32x8[6]",
            c"5",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            850
        );
        expect_eq!(
            shuffle32x8[7].p(),
            Ptr::to(&mut 4),
            u8,
            i32,
            c"shuffle32x8[7]",
            c"4",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            851
        );
        let mut control: u8 = 0;
        expect_true!(
            SimdShuffleTest::try_match_vpshufd(shuffle32x8.cast(), control.p()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchVpshufd(shuffle32x8, &control)",
            854
        );
        expect_eq_2!(
            control.p(),
            Ptr::to(&mut 0b00_01_10_11),
            u8,
            i32,
            c"control",
            c"0b00'01'10'11",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            855
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_VPSHUFD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match_vpshufd_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH_VPSHUFD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TryMatchVpshufd".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    837,
                ))
                .0,
            ),
            get_type_id_simd_shuffle_test(),
            SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                837,
            ),
            SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(),
                837,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatchVpshufdTest>(
                    TestFactoryImpl::<SimdShuffleTestTryMatchVpshufdTest>::new_simd_shuffle_test_try_match_vpshufd_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SimdShuffleTestTryMatchVpshufdTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH_VPSHUFD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatchVpshufdTestVtable {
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
pub struct SimdShuffleTestTryMatchShufps256Test {
    pub base: SimdShuffleTest,
}

rt::derives!(SimdShuffleTestTryMatchShufps256Test, base: SimdShuffleTest);

impl SimdShuffleTestTryMatchShufps256Test {
    pub unsafe fn test_body(&self) {
        rt::local!(shuffle32x8, [u8; 8]);
        expect_true!(SimdShuffleTest::try_match32x8_shuffle(Ptr::to(&mut array::<u8, 32> { __elems: [12, 13, 14, 15, 8, 9, 10, 11, 36, 37, 38, 39, 32, 33, 34, 35, 28, 29, 30, 31, 24, 25, 26, 27,
                52, 53, 54, 55, 48, 49, 50, 51] }), shuffle32x8.cast()), c"../../test/unittests/compiler/simd-shuffle-unittest.cc", c"TryMatch32x8Shuffle( {{12, 13, 14, 15, 8, 9, 10, 11, 36, 37, 38, 39, 32, 33, 34, 35, 28, 29, 30, 31, 24, 25, 26, 27, 52, 53, 54, 55, 48, 49, 50, 51}}, shuffle32x8)", 863);
        expect_eq!(
            shuffle32x8[0].p(),
            Ptr::to(&mut 3),
            u8,
            i32,
            c"shuffle32x8[0]",
            c"3",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            864
        );
        expect_eq!(
            shuffle32x8[1].p(),
            Ptr::to(&mut 2),
            u8,
            i32,
            c"shuffle32x8[1]",
            c"2",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            865
        );
        expect_eq!(
            shuffle32x8[2].p(),
            Ptr::to(&mut 9),
            u8,
            i32,
            c"shuffle32x8[2]",
            c"9",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            866
        );
        expect_eq!(
            shuffle32x8[3].p(),
            Ptr::to(&mut 8),
            u8,
            i32,
            c"shuffle32x8[3]",
            c"8",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            867
        );
        expect_eq!(
            shuffle32x8[4].p(),
            Ptr::to(&mut 7),
            u8,
            i32,
            c"shuffle32x8[4]",
            c"7",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            868
        );
        expect_eq!(
            shuffle32x8[5].p(),
            Ptr::to(&mut 6),
            u8,
            i32,
            c"shuffle32x8[5]",
            c"6",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            869
        );
        expect_eq!(
            shuffle32x8[6].p(),
            Ptr::to(&mut 13),
            u8,
            i32,
            c"shuffle32x8[6]",
            c"13",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            870
        );
        expect_eq!(
            shuffle32x8[7].p(),
            Ptr::to(&mut 12),
            u8,
            i32,
            c"shuffle32x8[7]",
            c"12",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            871
        );
        let mut control: u8 = 0;
        expect_true!(
            SimdShuffleTest::try_match_shufps256(shuffle32x8.cast(), control.p()),
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            c"TryMatchShufps256(shuffle32x8, &control)",
            874
        );
        expect_eq_2!(
            control.p(),
            Ptr::to(&mut 0b00_01_10_11),
            u8,
            i32,
            c"control",
            c"0b00'01'10'11",
            c"../../test/unittests/compiler/simd-shuffle-unittest.cc",
            875
        );
    }
}

pub static SIMD_SHUFFLE_TEST_TRY_MATCH_SHUFPS256_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simd_shuffle_test_try_match_shufps256_test_test_info() {
    *SIMD_SHUFFLE_TEST_TRY_MATCH_SHUFPS256_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimdShuffleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryMatchShufps256".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 858)).0), get_type_id_simd_shuffle_test(), SuiteApiResolver::<SimdShuffleTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 858), SuiteApiResolver::<SimdShuffleTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simd-shuffle-unittest.cc".p(), 858), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimdShuffleTestTryMatchShufps256Test>(TestFactoryImpl::<SimdShuffleTestTryMatchShufps256Test>::new_simd_shuffle_test_try_match_shufps256_test())).0).release().cast())
    };
}

impl SimdShuffleTestTryMatchShufps256Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SimdShuffleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIMD_SHUFFLE_TEST_TRY_MATCH_SHUFPS256_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimdShuffleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimdShuffleTestTryMatchShufps256TestVtable {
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
