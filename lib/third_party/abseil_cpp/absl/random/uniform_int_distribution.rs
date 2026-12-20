// Copyright 2017 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: uniform_int_distribution.h
// -----------------------------------------------------------------------------
//
// This header defines a class for representing a uniform integer distribution
// over the closed (inclusive) interval [a,b]. You use this distribution in
// combination with an Abseil random bit generator to produce random values
// according to the rules of the distribution.
//
// `absl::uniform_int_distribution` is a drop-in replacement for the C++11
// `std::uniform_int_distribution` [rand.dist.uni.int] but is considerably
// faster than the libstdc++ implementation.
//
// From third_party/abseil-cpp/absl/random/uniform_int_distribution.h

use crate::lib::__random::mersenne_twister_engine::mt19937;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::internal::fast_uniform_bits::FastUniformBits;
use crate::lib::third_party::abseil_cpp::absl::random::internal::wide_multiply::wide_multiply;
use crate::lib::third_party::abseil_cpp::absl::random::random::BitGen;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

/// absl::uniform_int_distribution<T>
///
/// This distribution produces random integer values uniformly distributed in the
/// closed (inclusive) interval [a, b].
///
/// Example:
///
///   absl::BitGen gen;
///
///   // Use the distribution to produce a value between 1 and 6, inclusive.
///   int die_roll = absl::uniform_int_distribution<int>(1, 6)(gen);
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution<IntType, T> {
    pub param_: uniform_int_distribution_param_type<IntType, T>,
}

/// param_type
#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_param_type<IntType, T> {
    pub lo_: IntType,
    pub range_: T,
}

impl uniform_int_distribution_param_type<i8, u8> {
    #[inline]
    pub unsafe fn new(lo: i8, hi: i8) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo_: lo, range_: (hi as u8).wrapping_sub(lo as u8) }
    }
}

impl uniform_int_distribution_param_type<i32, u32> {
    #[inline]
    pub unsafe fn new_i32(lo: i32, hi: i32) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo_: lo, range_: (hi as u32).wrapping_sub(lo as u32) }
    }
}

impl uniform_int_distribution_param_type<i64, usize> {
    #[inline]
    pub unsafe fn new_i64(lo: i64, hi: i64) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo_: lo, range_: (hi as usize).wrapping_sub(lo as usize) }
    }
}

impl uniform_int_distribution_param_type<isize, usize> {
    #[inline]
    pub unsafe fn new_isize(lo: isize, hi: isize) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo_: lo, range_: (hi as usize).wrapping_sub(lo as usize) }
    }
}

impl uniform_int_distribution_param_type<i16, u16> {
    #[inline]
    pub unsafe fn new_i16(lo: i16, hi: i16) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo_: lo, range_: (hi as u16).wrapping_sub(lo as u16) }
    }
}

impl uniform_int_distribution_param_type<u8, u8> {
    #[inline]
    pub unsafe fn new_u8(lo: u8, hi: u8) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo_: lo, range_: hi.wrapping_sub(lo) }
    }
}

impl uniform_int_distribution_param_type<u32, u32> {
    #[inline]
    pub unsafe fn new_u32(lo: u32, hi: u32) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo_: lo, range_: hi.wrapping_sub(lo) }
    }
}

impl uniform_int_distribution_param_type<u64, usize> {
    #[inline]
    pub unsafe fn new_u64(lo: u64, hi: u64) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo_: lo, range_: (hi as usize).wrapping_sub(lo as usize) }
    }
}

impl uniform_int_distribution_param_type<usize, usize> {
    #[inline]
    pub unsafe fn new_usize(lo: usize, hi: usize) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo_: lo, range_: hi.wrapping_sub(lo) }
    }
}

impl uniform_int_distribution_param_type<u16, u16> {
    #[inline]
    pub unsafe fn new_u16(lo: u16, hi: u16) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo_: lo, range_: hi.wrapping_sub(lo) }
    }
}

impl<IntType: Copy, T: Copy> uniform_int_distribution_param_type<IntType, T> {
    #[inline]
    pub unsafe fn a(self) -> IntType { self.lo_ }

    #[inline]
    pub unsafe fn range(self) -> T { self.range_ }
}

impl uniform_int_distribution<i8, u8> {
    #[inline]
    pub unsafe fn new(lo: i8, hi: i8) -> Self {
        Self { param_: uniform_int_distribution_param_type::<i8, u8>::new(lo, hi) }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, gen_: *mut FuzzingMockStream) -> i8 {
        // NOLINT(runtime/references)
        Self::call_param_type_ref(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn call_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<i8, u8>,
    ) -> i8 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_FuzzingMockStream_ref_u8_197(this, gen_, param.range()) as i8)
    }
}

impl uniform_int_distribution<i32, u32> {
    #[inline]
    pub unsafe fn new_i32(lo: i32, hi: i32) -> Self {
        Self { param_: uniform_int_distribution_param_type::<i32, u32>::new_i32(lo, hi) }
    }

    #[inline]
    pub unsafe fn absl_call_BitGenRef_BitGenRef_ref_122_4a898(this: *mut Self, gen_: *mut BitGenRef) -> i32 {
        // NOLINT(runtime/references)
        Self::absl_call_BitGenRef_BitGenRef_ref_param_type_ref_127_165fa(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_b3164(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
    ) -> i32 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_0d780(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn call_mt19937(this: *mut Self, gen_: *mut mt19937) -> i32 {
        // NOLINT(runtime/references)
        Self::call_mt19937_param_type_ref(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_BitGenRef_BitGenRef_ref_param_type_ref_127_165fa(
        this: *mut Self,
        gen_: *mut BitGenRef,
        param: uniform_int_distribution_param_type<i32, u32>,
    ) -> i32 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_u32(this, gen_, param.range()) as i32)
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_0d780(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<i32, u32>,
    ) -> i32 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_FuzzingMockStream_ref_u32_197(this, gen_, param.range()) as i32)
    }

    #[inline]
    pub unsafe fn call_mt19937_param_type_ref(
        this: *mut Self,
        gen_: *mut mt19937,
        param: uniform_int_distribution_param_type<i32, u32>,
    ) -> i32 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_mt19937(this, gen_, param.range()) as i32)
    }

    /// Generates a value in the *closed* interval [0, R]
    pub unsafe fn Generate_mt19937(this: *mut Self, g: *mut mt19937, R: u32) -> u32 {
        let mut fast_bits = rt::room!(FastUniformBits<u32>);
        let mut bits =
            FastUniformBits::<u32>::random_internal_call_mt19937_mt19937_ref_122_75360(&raw mut fast_bits, g);
        let Lim = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        // Generates a uniform variate on [0, Lim) using fixed-point multiplication.
        // The above fast-path guarantees that Lim is representable in unsigned_type.
        //
        // Algorithm adapted from
        // http://lemire.me/blog/2016/06/30/fast-random-shuffling/, with added
        // explanation.
        //
        // The algorithm creates a uniform variate `bits` in the interval [0, 2^N),
        // and treats it as the fractional part of a fixed-point real value in [0, 1),
        // multiplied by 2^N.  For example, 0.25 would be represented as 2^(N - 2),
        // because 2^N * 0.25 == 2^(N - 2).
        //
        // Next, `bits` and `Lim` are multiplied with a wide-multiply to bring the
        // value into the range [0, Lim).  The integral part (the high word of the
        // multiplication result) is then very nearly the desired result.  However,
        // this is not quite accurate; viewing the multiplication result as one
        // double-width integer, the resulting values for the sample are mapped as
        // follows:
        //
        // If the result lies in this interval:       Return this value:
        //        [0, 2^N)                                    0
        //        [2^N, 2 * 2^N)                              1
        //        ...                                         ...
        //        [K * 2^N, (K + 1) * 2^N)                    K
        //        ...                                         ...
        //        [(Lim - 1) * 2^N, Lim * 2^N)                Lim - 1
        //
        // While all of these intervals have the same size, the result of `bits * Lim`
        // must be a multiple of `Lim`, and not all of these intervals contain the
        // same number of multiples of `Lim`.  In particular, some contain
        // `F = floor(2^N / Lim)` and some contain `F + 1 = ceil(2^N / Lim)`.  This
        // difference produces a small nonuniformity, which is corrected by applying
        // rejection sampling to one of the values in the "larger intervals" (i.e.,
        // the intervals containing `F + 1` multiples of `Lim`.
        //
        // An interval contains `F + 1` multiples of `Lim` if and only if its smallest
        // value modulo 2^N is less than `2^N % Lim`.  The unique value satisfying
        // this property is used as the one for rejection.  That is, a value of
        // `bits * Lim` is rejected if `(bit * Lim) % 2^N < (2^N % Lim)`.

        let mut product = wide_multiply::<u32>::multiply_u32(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<u32>::lo_usize(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: u32 = rt::rem(u32::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply::<u32>::lo_usize(product) < threshold {
                bits =
                    FastUniformBits::<u32>::random_internal_call_mt19937_mt19937_ref_122_75360(&raw mut fast_bits, g);
                product = wide_multiply::<u32>::multiply_u32(bits, Lim);
            }
        }
        wide_multiply::<u32>::hi_usize(product)
    }
}

impl uniform_int_distribution<i64, usize> {
    #[inline]
    pub unsafe fn new_i64(lo: i64, hi: i64) -> Self {
        Self { param_: uniform_int_distribution_param_type::<i64, usize>::new_i64(lo, hi) }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_05a04(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
    ) -> i64 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_7736e(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_7736e(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<i64, usize>,
    ) -> i64 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_FuzzingMockStream_ref_usize_197(this, gen_, param.range()) as i64)
    }
}

impl uniform_int_distribution<isize, usize> {
    #[inline]
    pub unsafe fn new_isize(lo: isize, hi: isize) -> Self {
        Self { param_: uniform_int_distribution_param_type::<isize, usize>::new_isize(lo, hi) }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_f2b16(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
    ) -> isize {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_1a4b3(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_1a4b3(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<isize, usize>,
    ) -> isize {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_FuzzingMockStream_ref_usize_197(this, gen_, param.range()) as isize)
    }
}

impl uniform_int_distribution<i16, u16> {
    #[inline]
    pub unsafe fn new_i16(lo: i16, hi: i16) -> Self {
        Self { param_: uniform_int_distribution_param_type::<i16, u16>::new_i16(lo, hi) }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_3b3d3(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
    ) -> i16 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_ac818(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_ac818(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<i16, u16>,
    ) -> i16 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_FuzzingMockStream_ref_u16_197(this, gen_, param.range()) as i16)
    }
}

impl uniform_int_distribution<u8, u8> {
    #[inline]
    pub unsafe fn new_u8(lo: u8, hi: u8) -> Self {
        Self { param_: uniform_int_distribution_param_type::<u8, u8>::new_u8(lo, hi) }
    }

    #[inline]
    pub unsafe fn absl_call_BitGenRef_BitGenRef_ref_122_34340(this: *mut Self, gen_: *mut BitGenRef) -> u8 {
        // NOLINT(runtime/references)
        Self::absl_call_BitGenRef_BitGenRef_ref_param_type_ref_127_ab142(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_72d35(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
    ) -> u8 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_30a87(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_BitGenRef_BitGenRef_ref_param_type_ref_127_ab142(
        this: *mut Self,
        gen_: *mut BitGenRef,
        param: uniform_int_distribution_param_type<u8, u8>,
    ) -> u8 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate(this, gen_, param.range()))
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_30a87(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<u8, u8>,
    ) -> u8 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_FuzzingMockStream_ref_u8_197(this, gen_, param.range()))
    }
}

impl uniform_int_distribution<u32, u32> {
    #[inline]
    pub unsafe fn new_u32(lo: u32, hi: u32) -> Self {
        Self { param_: uniform_int_distribution_param_type::<u32, u32>::new_u32(lo, hi) }
    }

    #[inline]
    pub unsafe fn call_BitGen(this: *mut Self, gen_: *mut BitGen) -> u32 {
        // NOLINT(runtime/references)
        Self::call_BitGen_param_type_ref(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_BitGenRef_BitGenRef_ref_122_0dd54(this: *mut Self, gen_: *mut BitGenRef) -> u32 {
        // NOLINT(runtime/references)
        Self::absl_call_BitGenRef_BitGenRef_ref_param_type_ref_127_b83cf(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_e84ea(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
    ) -> u32 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_836e1(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn call_BitGen_param_type_ref(
        this: *mut Self,
        gen_: *mut BitGen,
        param: uniform_int_distribution_param_type<u32, u32>,
    ) -> u32 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_BitGen(this, gen_, param.range()))
    }

    #[inline]
    pub unsafe fn absl_call_BitGenRef_BitGenRef_ref_param_type_ref_127_b83cf(
        this: *mut Self,
        gen_: *mut BitGenRef,
        param: uniform_int_distribution_param_type<u32, u32>,
    ) -> u32 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_u32(this, gen_, param.range()))
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_836e1(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<u32, u32>,
    ) -> u32 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_FuzzingMockStream_ref_u32_197(this, gen_, param.range()))
    }

    pub unsafe fn Generate_BitGen(this: *mut Self, g: *mut BitGen, R: u32) -> u32 {
        let mut fast_bits = rt::room!(FastUniformBits<u32>);
        let mut bits = FastUniformBits::<u32>::call_BitGen(&raw mut fast_bits, g);
        let Lim = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        // Generates a uniform variate on [0, Lim) using fixed-point multiplication.
        // The above fast-path guarantees that Lim is representable in unsigned_type.
        //
        // Algorithm adapted from
        // http://lemire.me/blog/2016/06/30/fast-random-shuffling/, with added
        // explanation.
        //
        // The algorithm creates a uniform variate `bits` in the interval [0, 2^N),
        // and treats it as the fractional part of a fixed-point real value in [0, 1),
        // multiplied by 2^N.  For example, 0.25 would be represented as 2^(N - 2),
        // because 2^N * 0.25 == 2^(N - 2).
        //
        // Next, `bits` and `Lim` are multiplied with a wide-multiply to bring the
        // value into the range [0, Lim).  The integral part (the high word of the
        // multiplication result) is then very nearly the desired result.  However,
        // this is not quite accurate; viewing the multiplication result as one
        // double-width integer, the resulting values for the sample are mapped as
        // follows:
        //
        // If the result lies in this interval:       Return this value:
        //        [0, 2^N)                                    0
        //        [2^N, 2 * 2^N)                              1
        //        ...                                         ...
        //        [K * 2^N, (K + 1) * 2^N)                    K
        //        ...                                         ...
        //        [(Lim - 1) * 2^N, Lim * 2^N)                Lim - 1
        //
        // While all of these intervals have the same size, the result of `bits * Lim`
        // must be a multiple of `Lim`, and not all of these intervals contain the
        // same number of multiples of `Lim`.  In particular, some contain
        // `F = floor(2^N / Lim)` and some contain `F + 1 = ceil(2^N / Lim)`.  This
        // difference produces a small nonuniformity, which is corrected by applying
        // rejection sampling to one of the values in the "larger intervals" (i.e.,
        // the intervals containing `F + 1` multiples of `Lim`.
        //
        // An interval contains `F + 1` multiples of `Lim` if and only if its smallest
        // value modulo 2^N is less than `2^N % Lim`.  The unique value satisfying
        // this property is used as the one for rejection.  That is, a value of
        // `bits * Lim` is rejected if `(bit * Lim) % 2^N < (2^N % Lim)`.

        let mut product = wide_multiply::<u32>::multiply_u32(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<u32>::lo_usize(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: u32 = rt::rem(u32::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply::<u32>::lo_usize(product) < threshold {
                bits = FastUniformBits::<u32>::call_BitGen(&raw mut fast_bits, g);
                product = wide_multiply::<u32>::multiply_u32(bits, Lim);
            }
        }
        wide_multiply::<u32>::hi_usize(product)
    }
}

impl uniform_int_distribution<u64, usize> {
    #[inline]
    pub unsafe fn new_u64(lo: u64, hi: u64) -> Self {
        Self { param_: uniform_int_distribution_param_type::<u64, usize>::new_u64(lo, hi) }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_f64e1(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
    ) -> u64 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_dacfc(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_dacfc(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<u64, usize>,
    ) -> u64 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_FuzzingMockStream_ref_usize_197(this, gen_, param.range()) as u64)
    }
}

impl uniform_int_distribution<usize, usize> {
    #[inline]
    pub unsafe fn new_usize(lo: usize, hi: usize) -> Self {
        Self { param_: uniform_int_distribution_param_type::<usize, usize>::new_usize(lo, hi) }
    }

    #[inline]
    pub unsafe fn absl_call_BitGenRef_BitGenRef_ref_122_3e739(this: *mut Self, gen_: *mut BitGenRef) -> usize {
        // NOLINT(runtime/references)
        Self::absl_call_BitGenRef_BitGenRef_ref_param_type_ref_127_b8cbc(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_5e44d(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
    ) -> usize {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_75a4d(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_BitGenRef_BitGenRef_ref_param_type_ref_127_b8cbc(
        this: *mut Self,
        gen_: *mut BitGenRef,
        param: uniform_int_distribution_param_type<usize, usize>,
    ) -> usize {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_BitGenRef_usize(this, gen_, param.range()))
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_75a4d(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<usize, usize>,
    ) -> usize {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_FuzzingMockStream_ref_usize_197(this, gen_, param.range()))
    }

    pub unsafe fn Generate_BitGenRef_usize(this: *mut Self, g: *mut BitGenRef, R: usize) -> usize {
        let mut fast_bits = rt::room!(FastUniformBits<usize>);
        let mut bits =
            FastUniformBits::<usize>::random_internal_call_BitGenRef_BitGenRef_ref_122_a8f79(&raw mut fast_bits, g);
        let Lim = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        // Generates a uniform variate on [0, Lim) using fixed-point multiplication.
        // The above fast-path guarantees that Lim is representable in unsigned_type.
        //
        // Algorithm adapted from
        // http://lemire.me/blog/2016/06/30/fast-random-shuffling/, with added
        // explanation.
        //
        // The algorithm creates a uniform variate `bits` in the interval [0, 2^N),
        // and treats it as the fractional part of a fixed-point real value in [0, 1),
        // multiplied by 2^N.  For example, 0.25 would be represented as 2^(N - 2),
        // because 2^N * 0.25 == 2^(N - 2).
        //
        // Next, `bits` and `Lim` are multiplied with a wide-multiply to bring the
        // value into the range [0, Lim).  The integral part (the high word of the
        // multiplication result) is then very nearly the desired result.  However,
        // this is not quite accurate; viewing the multiplication result as one
        // double-width integer, the resulting values for the sample are mapped as
        // follows:
        //
        // If the result lies in this interval:       Return this value:
        //        [0, 2^N)                                    0
        //        [2^N, 2 * 2^N)                              1
        //        ...                                         ...
        //        [K * 2^N, (K + 1) * 2^N)                    K
        //        ...                                         ...
        //        [(Lim - 1) * 2^N, Lim * 2^N)                Lim - 1
        //
        // While all of these intervals have the same size, the result of `bits * Lim`
        // must be a multiple of `Lim`, and not all of these intervals contain the
        // same number of multiples of `Lim`.  In particular, some contain
        // `F = floor(2^N / Lim)` and some contain `F + 1 = ceil(2^N / Lim)`.  This
        // difference produces a small nonuniformity, which is corrected by applying
        // rejection sampling to one of the values in the "larger intervals" (i.e.,
        // the intervals containing `F + 1` multiples of `Lim`.
        //
        // An interval contains `F + 1` multiples of `Lim` if and only if its smallest
        // value modulo 2^N is less than `2^N % Lim`.  The unique value satisfying
        // this property is used as the one for rejection.  That is, a value of
        // `bits * Lim` is rejected if `(bit * Lim) % 2^N < (2^N % Lim)`.

        let mut product = wide_multiply::<usize>::multiply_usize(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<usize>::lo_uint128(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: usize = rt::rem(usize::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply::<usize>::lo_uint128(product) < threshold {
                bits = FastUniformBits::<usize>::random_internal_call_BitGenRef_BitGenRef_ref_122_a8f79(
                    &raw mut fast_bits,
                    g,
                );
                product = wide_multiply::<usize>::multiply_usize(bits, Lim);
            }
        }
        wide_multiply::<usize>::hi_uint128(product)
    }
}

impl uniform_int_distribution<u16, u16> {
    #[inline]
    pub unsafe fn new_u16(lo: u16, hi: u16) -> Self {
        Self { param_: uniform_int_distribution_param_type::<u16, u16>::new_u16(lo, hi) }
    }

    #[inline]
    pub unsafe fn absl_call_BitGenRef_BitGenRef_ref_122_342d4(this: *mut Self, gen_: *mut BitGenRef) -> u16 {
        // NOLINT(runtime/references)
        Self::absl_call_BitGenRef_BitGenRef_ref_param_type_ref_127_0e638(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_122_acbf9(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
    ) -> u16 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_9b66f(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_BitGenRef_BitGenRef_ref_param_type_ref_127_0e638(
        this: *mut Self,
        gen_: *mut BitGenRef,
        param: uniform_int_distribution_param_type<u16, u16>,
    ) -> u16 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_BitGenRef(this, gen_, param.range()))
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_127_9b66f(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<u16, u16>,
    ) -> u16 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate_FuzzingMockStream_ref_u16_197(this, gen_, param.range()))
    }

    pub unsafe fn Generate_BitGenRef(this: *mut Self, g: *mut BitGenRef, R: u16) -> u16 {
        let mut fast_bits = rt::room!(FastUniformBits<u16>);
        let mut bits =
            FastUniformBits::<u16>::random_internal_call_BitGenRef_BitGenRef_ref_122_d41ad(&raw mut fast_bits, g);
        let Lim = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        // Generates a uniform variate on [0, Lim) using fixed-point multiplication.
        // The above fast-path guarantees that Lim is representable in unsigned_type.
        //
        // Algorithm adapted from
        // http://lemire.me/blog/2016/06/30/fast-random-shuffling/, with added
        // explanation.
        //
        // The algorithm creates a uniform variate `bits` in the interval [0, 2^N),
        // and treats it as the fractional part of a fixed-point real value in [0, 1),
        // multiplied by 2^N.  For example, 0.25 would be represented as 2^(N - 2),
        // because 2^N * 0.25 == 2^(N - 2).
        //
        // Next, `bits` and `Lim` are multiplied with a wide-multiply to bring the
        // value into the range [0, Lim).  The integral part (the high word of the
        // multiplication result) is then very nearly the desired result.  However,
        // this is not quite accurate; viewing the multiplication result as one
        // double-width integer, the resulting values for the sample are mapped as
        // follows:
        //
        // If the result lies in this interval:       Return this value:
        //        [0, 2^N)                                    0
        //        [2^N, 2 * 2^N)                              1
        //        ...                                         ...
        //        [K * 2^N, (K + 1) * 2^N)                    K
        //        ...                                         ...
        //        [(Lim - 1) * 2^N, Lim * 2^N)                Lim - 1
        //
        // While all of these intervals have the same size, the result of `bits * Lim`
        // must be a multiple of `Lim`, and not all of these intervals contain the
        // same number of multiples of `Lim`.  In particular, some contain
        // `F = floor(2^N / Lim)` and some contain `F + 1 = ceil(2^N / Lim)`.  This
        // difference produces a small nonuniformity, which is corrected by applying
        // rejection sampling to one of the values in the "larger intervals" (i.e.,
        // the intervals containing `F + 1` multiples of `Lim`.
        //
        // An interval contains `F + 1` multiples of `Lim` if and only if its smallest
        // value modulo 2^N is less than `2^N % Lim`.  The unique value satisfying
        // this property is used as the one for rejection.  That is, a value of
        // `bits * Lim` is rejected if `(bit * Lim) % 2^N < (2^N % Lim)`.

        let mut product = wide_multiply::<u16>::multiply_u16(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<u16>::lo_u32(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem((u16::MAX as i32).wrapping_sub(Lim as i32).wrapping_add(1), Lim as i32) as u16;
            while wide_multiply::<u16>::lo_u32(product) < threshold {
                bits = FastUniformBits::<u16>::random_internal_call_BitGenRef_BitGenRef_ref_122_d41ad(
                    &raw mut fast_bits,
                    g,
                );
                product = wide_multiply::<u16>::multiply_u16(bits, Lim);
            }
        }
        wide_multiply::<u16>::hi_u32(product)
    }
}

impl uniform_int_distribution<i8, u8> {
    #[inline]
    pub unsafe fn absl_call_BitGenRef_BitGenRef_ref_122_02c79(this: *mut Self, gen_: *mut BitGenRef) -> i8 {
        // NOLINT(runtime/references)
        Self::absl_call_BitGenRef_BitGenRef_ref_param_type_ref_127_13330(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn absl_call_BitGenRef_BitGenRef_ref_param_type_ref_127_13330(
        this: *mut Self,
        gen_: *mut BitGenRef,
        param: uniform_int_distribution_param_type<i8, u8>,
    ) -> i8 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::Generate(this, gen_, param.range()) as i8)
    }
}

impl<IntType: Copy, T: Copy> uniform_int_distribution<IntType, T> {
    #[inline]
    pub unsafe fn param(self) -> uniform_int_distribution_param_type<IntType, T> { self.param_ }
}

impl<IntType: Copy> uniform_int_distribution<IntType, u8> {
    pub unsafe fn Generate(this: *mut Self, g: *mut BitGenRef, R: u8) -> u8 {
        let mut fast_bits = rt::room!(FastUniformBits<u8>);
        let mut bits =
            FastUniformBits::<u8>::random_internal_call_BitGenRef_BitGenRef_ref_122_06f12(&raw mut fast_bits, g);
        let Lim = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        // Generates a uniform variate on [0, Lim) using fixed-point multiplication.
        // The above fast-path guarantees that Lim is representable in unsigned_type.
        //
        // Algorithm adapted from
        // http://lemire.me/blog/2016/06/30/fast-random-shuffling/, with added
        // explanation.
        //
        // The algorithm creates a uniform variate `bits` in the interval [0, 2^N),
        // and treats it as the fractional part of a fixed-point real value in [0, 1),
        // multiplied by 2^N.  For example, 0.25 would be represented as 2^(N - 2),
        // because 2^N * 0.25 == 2^(N - 2).
        //
        // Next, `bits` and `Lim` are multiplied with a wide-multiply to bring the
        // value into the range [0, Lim).  The integral part (the high word of the
        // multiplication result) is then very nearly the desired result.  However,
        // this is not quite accurate; viewing the multiplication result as one
        // double-width integer, the resulting values for the sample are mapped as
        // follows:
        //
        // If the result lies in this interval:       Return this value:
        //        [0, 2^N)                                    0
        //        [2^N, 2 * 2^N)                              1
        //        ...                                         ...
        //        [K * 2^N, (K + 1) * 2^N)                    K
        //        ...                                         ...
        //        [(Lim - 1) * 2^N, Lim * 2^N)                Lim - 1
        //
        // While all of these intervals have the same size, the result of `bits * Lim`
        // must be a multiple of `Lim`, and not all of these intervals contain the
        // same number of multiples of `Lim`.  In particular, some contain
        // `F = floor(2^N / Lim)` and some contain `F + 1 = ceil(2^N / Lim)`.  This
        // difference produces a small nonuniformity, which is corrected by applying
        // rejection sampling to one of the values in the "larger intervals" (i.e.,
        // the intervals containing `F + 1` multiples of `Lim`.
        //
        // An interval contains `F + 1` multiples of `Lim` if and only if its smallest
        // value modulo 2^N is less than `2^N % Lim`.  The unique value satisfying
        // this property is used as the one for rejection.  That is, a value of
        // `bits * Lim` is rejected if `(bit * Lim) % 2^N < (2^N % Lim)`.

        let mut product = wide_multiply::<u8>::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<u8>::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem((u8::MAX as i32).wrapping_sub(Lim as i32).wrapping_add(1), Lim as i32) as u8;
            while wide_multiply::<u8>::lo(product) < threshold {
                bits = FastUniformBits::<u8>::random_internal_call_BitGenRef_BitGenRef_ref_122_06f12(
                    &raw mut fast_bits,
                    g,
                );
                product = wide_multiply::<u8>::multiply(bits, Lim);
            }
        }
        wide_multiply::<u8>::hi(product)
    }

    pub unsafe fn Generate_FuzzingMockStream_ref_u8_197(this: *mut Self, g: *mut FuzzingMockStream, R: u8) -> u8 {
        let mut fast_bits = rt::room!(FastUniformBits<u8>);
        let mut bits = FastUniformBits::<u8>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_3ed35(
            &raw mut fast_bits,
            g,
        );
        let Lim = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        // Generates a uniform variate on [0, Lim) using fixed-point multiplication.
        // The above fast-path guarantees that Lim is representable in unsigned_type.
        //
        // Algorithm adapted from
        // http://lemire.me/blog/2016/06/30/fast-random-shuffling/, with added
        // explanation.
        //
        // The algorithm creates a uniform variate `bits` in the interval [0, 2^N),
        // and treats it as the fractional part of a fixed-point real value in [0, 1),
        // multiplied by 2^N.  For example, 0.25 would be represented as 2^(N - 2),
        // because 2^N * 0.25 == 2^(N - 2).
        //
        // Next, `bits` and `Lim` are multiplied with a wide-multiply to bring the
        // value into the range [0, Lim).  The integral part (the high word of the
        // multiplication result) is then very nearly the desired result.  However,
        // this is not quite accurate; viewing the multiplication result as one
        // double-width integer, the resulting values for the sample are mapped as
        // follows:
        //
        // If the result lies in this interval:       Return this value:
        //        [0, 2^N)                                    0
        //        [2^N, 2 * 2^N)                              1
        //        ...                                         ...
        //        [K * 2^N, (K + 1) * 2^N)                    K
        //        ...                                         ...
        //        [(Lim - 1) * 2^N, Lim * 2^N)                Lim - 1
        //
        // While all of these intervals have the same size, the result of `bits * Lim`
        // must be a multiple of `Lim`, and not all of these intervals contain the
        // same number of multiples of `Lim`.  In particular, some contain
        // `F = floor(2^N / Lim)` and some contain `F + 1 = ceil(2^N / Lim)`.  This
        // difference produces a small nonuniformity, which is corrected by applying
        // rejection sampling to one of the values in the "larger intervals" (i.e.,
        // the intervals containing `F + 1` multiples of `Lim`.
        //
        // An interval contains `F + 1` multiples of `Lim` if and only if its smallest
        // value modulo 2^N is less than `2^N % Lim`.  The unique value satisfying
        // this property is used as the one for rejection.  That is, a value of
        // `bits * Lim` is rejected if `(bit * Lim) % 2^N < (2^N % Lim)`.

        let mut product = wide_multiply::<u8>::multiply(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<u8>::lo(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem((u8::MAX as i32).wrapping_sub(Lim as i32).wrapping_add(1), Lim as i32) as u8;
            while wide_multiply::<u8>::lo(product) < threshold {
                bits = FastUniformBits::<u8>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_3ed35(
                    &raw mut fast_bits,
                    g,
                );
                product = wide_multiply::<u8>::multiply(bits, Lim);
            }
        }
        wide_multiply::<u8>::hi(product)
    }
}

impl<IntType: Copy> uniform_int_distribution<IntType, u32> {
    pub unsafe fn Generate_u32(this: *mut Self, g: *mut BitGenRef, R: u32) -> u32 {
        let mut fast_bits = rt::room!(FastUniformBits<u32>);
        let mut bits =
            FastUniformBits::<u32>::random_internal_call_BitGenRef_BitGenRef_ref_122_5752d(&raw mut fast_bits, g);
        let Lim = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        // Generates a uniform variate on [0, Lim) using fixed-point multiplication.
        // The above fast-path guarantees that Lim is representable in unsigned_type.
        //
        // Algorithm adapted from
        // http://lemire.me/blog/2016/06/30/fast-random-shuffling/, with added
        // explanation.
        //
        // The algorithm creates a uniform variate `bits` in the interval [0, 2^N),
        // and treats it as the fractional part of a fixed-point real value in [0, 1),
        // multiplied by 2^N.  For example, 0.25 would be represented as 2^(N - 2),
        // because 2^N * 0.25 == 2^(N - 2).
        //
        // Next, `bits` and `Lim` are multiplied with a wide-multiply to bring the
        // value into the range [0, Lim).  The integral part (the high word of the
        // multiplication result) is then very nearly the desired result.  However,
        // this is not quite accurate; viewing the multiplication result as one
        // double-width integer, the resulting values for the sample are mapped as
        // follows:
        //
        // If the result lies in this interval:       Return this value:
        //        [0, 2^N)                                    0
        //        [2^N, 2 * 2^N)                              1
        //        ...                                         ...
        //        [K * 2^N, (K + 1) * 2^N)                    K
        //        ...                                         ...
        //        [(Lim - 1) * 2^N, Lim * 2^N)                Lim - 1
        //
        // While all of these intervals have the same size, the result of `bits * Lim`
        // must be a multiple of `Lim`, and not all of these intervals contain the
        // same number of multiples of `Lim`.  In particular, some contain
        // `F = floor(2^N / Lim)` and some contain `F + 1 = ceil(2^N / Lim)`.  This
        // difference produces a small nonuniformity, which is corrected by applying
        // rejection sampling to one of the values in the "larger intervals" (i.e.,
        // the intervals containing `F + 1` multiples of `Lim`.
        //
        // An interval contains `F + 1` multiples of `Lim` if and only if its smallest
        // value modulo 2^N is less than `2^N % Lim`.  The unique value satisfying
        // this property is used as the one for rejection.  That is, a value of
        // `bits * Lim` is rejected if `(bit * Lim) % 2^N < (2^N % Lim)`.

        let mut product = wide_multiply::<u32>::multiply_u32(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<u32>::lo_usize(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: u32 = rt::rem(u32::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply::<u32>::lo_usize(product) < threshold {
                bits = FastUniformBits::<u32>::random_internal_call_BitGenRef_BitGenRef_ref_122_5752d(
                    &raw mut fast_bits,
                    g,
                );
                product = wide_multiply::<u32>::multiply_u32(bits, Lim);
            }
        }
        wide_multiply::<u32>::hi_usize(product)
    }

    pub unsafe fn Generate_FuzzingMockStream_ref_u32_197(this: *mut Self, g: *mut FuzzingMockStream, R: u32) -> u32 {
        let mut fast_bits = rt::room!(FastUniformBits<u32>);
        let mut bits = FastUniformBits::<u32>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_570b2(
            &raw mut fast_bits,
            g,
        );
        let Lim = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        // Generates a uniform variate on [0, Lim) using fixed-point multiplication.
        // The above fast-path guarantees that Lim is representable in unsigned_type.
        //
        // Algorithm adapted from
        // http://lemire.me/blog/2016/06/30/fast-random-shuffling/, with added
        // explanation.
        //
        // The algorithm creates a uniform variate `bits` in the interval [0, 2^N),
        // and treats it as the fractional part of a fixed-point real value in [0, 1),
        // multiplied by 2^N.  For example, 0.25 would be represented as 2^(N - 2),
        // because 2^N * 0.25 == 2^(N - 2).
        //
        // Next, `bits` and `Lim` are multiplied with a wide-multiply to bring the
        // value into the range [0, Lim).  The integral part (the high word of the
        // multiplication result) is then very nearly the desired result.  However,
        // this is not quite accurate; viewing the multiplication result as one
        // double-width integer, the resulting values for the sample are mapped as
        // follows:
        //
        // If the result lies in this interval:       Return this value:
        //        [0, 2^N)                                    0
        //        [2^N, 2 * 2^N)                              1
        //        ...                                         ...
        //        [K * 2^N, (K + 1) * 2^N)                    K
        //        ...                                         ...
        //        [(Lim - 1) * 2^N, Lim * 2^N)                Lim - 1
        //
        // While all of these intervals have the same size, the result of `bits * Lim`
        // must be a multiple of `Lim`, and not all of these intervals contain the
        // same number of multiples of `Lim`.  In particular, some contain
        // `F = floor(2^N / Lim)` and some contain `F + 1 = ceil(2^N / Lim)`.  This
        // difference produces a small nonuniformity, which is corrected by applying
        // rejection sampling to one of the values in the "larger intervals" (i.e.,
        // the intervals containing `F + 1` multiples of `Lim`.
        //
        // An interval contains `F + 1` multiples of `Lim` if and only if its smallest
        // value modulo 2^N is less than `2^N % Lim`.  The unique value satisfying
        // this property is used as the one for rejection.  That is, a value of
        // `bits * Lim` is rejected if `(bit * Lim) % 2^N < (2^N % Lim)`.

        let mut product = wide_multiply::<u32>::multiply_u32(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<u32>::lo_usize(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: u32 = rt::rem(u32::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply::<u32>::lo_usize(product) < threshold {
                bits = FastUniformBits::<u32>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_570b2(
                    &raw mut fast_bits,
                    g,
                );
                product = wide_multiply::<u32>::multiply_u32(bits, Lim);
            }
        }
        wide_multiply::<u32>::hi_usize(product)
    }
}

impl<IntType: Copy> uniform_int_distribution<IntType, usize> {
    pub unsafe fn Generate_FuzzingMockStream_ref_usize_197(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        R: usize,
    ) -> usize {
        let mut fast_bits = rt::room!(FastUniformBits<usize>);
        let mut bits = FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
            &raw mut fast_bits,
            g,
        );
        let Lim = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        // Generates a uniform variate on [0, Lim) using fixed-point multiplication.
        // The above fast-path guarantees that Lim is representable in unsigned_type.
        //
        // Algorithm adapted from
        // http://lemire.me/blog/2016/06/30/fast-random-shuffling/, with added
        // explanation.
        //
        // The algorithm creates a uniform variate `bits` in the interval [0, 2^N),
        // and treats it as the fractional part of a fixed-point real value in [0, 1),
        // multiplied by 2^N.  For example, 0.25 would be represented as 2^(N - 2),
        // because 2^N * 0.25 == 2^(N - 2).
        //
        // Next, `bits` and `Lim` are multiplied with a wide-multiply to bring the
        // value into the range [0, Lim).  The integral part (the high word of the
        // multiplication result) is then very nearly the desired result.  However,
        // this is not quite accurate; viewing the multiplication result as one
        // double-width integer, the resulting values for the sample are mapped as
        // follows:
        //
        // If the result lies in this interval:       Return this value:
        //        [0, 2^N)                                    0
        //        [2^N, 2 * 2^N)                              1
        //        ...                                         ...
        //        [K * 2^N, (K + 1) * 2^N)                    K
        //        ...                                         ...
        //        [(Lim - 1) * 2^N, Lim * 2^N)                Lim - 1
        //
        // While all of these intervals have the same size, the result of `bits * Lim`
        // must be a multiple of `Lim`, and not all of these intervals contain the
        // same number of multiples of `Lim`.  In particular, some contain
        // `F = floor(2^N / Lim)` and some contain `F + 1 = ceil(2^N / Lim)`.  This
        // difference produces a small nonuniformity, which is corrected by applying
        // rejection sampling to one of the values in the "larger intervals" (i.e.,
        // the intervals containing `F + 1` multiples of `Lim`.
        //
        // An interval contains `F + 1` multiples of `Lim` if and only if its smallest
        // value modulo 2^N is less than `2^N % Lim`.  The unique value satisfying
        // this property is used as the one for rejection.  That is, a value of
        // `bits * Lim` is rejected if `(bit * Lim) % 2^N < (2^N % Lim)`.

        let mut product = wide_multiply::<usize>::multiply_usize(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<usize>::lo_uint128(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: usize = rt::rem(usize::MAX.wrapping_sub(Lim).wrapping_add(1), Lim);
            while wide_multiply::<usize>::lo_uint128(product) < threshold {
                bits = FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut fast_bits,
                    g,
                );
                product = wide_multiply::<usize>::multiply_usize(bits, Lim);
            }
        }
        wide_multiply::<usize>::hi_uint128(product)
    }
}

impl<IntType: Copy> uniform_int_distribution<IntType, u16> {
    pub unsafe fn Generate_FuzzingMockStream_ref_u16_197(this: *mut Self, g: *mut FuzzingMockStream, R: u16) -> u16 {
        let mut fast_bits = rt::room!(FastUniformBits<u16>);
        let mut bits = FastUniformBits::<u16>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_1192e(
            &raw mut fast_bits,
            g,
        );
        let Lim = R.wrapping_add(1);
        if (R & Lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & R;
        }
        // Generates a uniform variate on [0, Lim) using fixed-point multiplication.
        // The above fast-path guarantees that Lim is representable in unsigned_type.
        //
        // Algorithm adapted from
        // http://lemire.me/blog/2016/06/30/fast-random-shuffling/, with added
        // explanation.
        //
        // The algorithm creates a uniform variate `bits` in the interval [0, 2^N),
        // and treats it as the fractional part of a fixed-point real value in [0, 1),
        // multiplied by 2^N.  For example, 0.25 would be represented as 2^(N - 2),
        // because 2^N * 0.25 == 2^(N - 2).
        //
        // Next, `bits` and `Lim` are multiplied with a wide-multiply to bring the
        // value into the range [0, Lim).  The integral part (the high word of the
        // multiplication result) is then very nearly the desired result.  However,
        // this is not quite accurate; viewing the multiplication result as one
        // double-width integer, the resulting values for the sample are mapped as
        // follows:
        //
        // If the result lies in this interval:       Return this value:
        //        [0, 2^N)                                    0
        //        [2^N, 2 * 2^N)                              1
        //        ...                                         ...
        //        [K * 2^N, (K + 1) * 2^N)                    K
        //        ...                                         ...
        //        [(Lim - 1) * 2^N, Lim * 2^N)                Lim - 1
        //
        // While all of these intervals have the same size, the result of `bits * Lim`
        // must be a multiple of `Lim`, and not all of these intervals contain the
        // same number of multiples of `Lim`.  In particular, some contain
        // `F = floor(2^N / Lim)` and some contain `F + 1 = ceil(2^N / Lim)`.  This
        // difference produces a small nonuniformity, which is corrected by applying
        // rejection sampling to one of the values in the "larger intervals" (i.e.,
        // the intervals containing `F + 1` multiples of `Lim`.
        //
        // An interval contains `F + 1` multiples of `Lim` if and only if its smallest
        // value modulo 2^N is less than `2^N % Lim`.  The unique value satisfying
        // this property is used as the one for rejection.  That is, a value of
        // `bits * Lim` is rejected if `(bit * Lim) % 2^N < (2^N % Lim)`.

        let mut product = wide_multiply::<u16>::multiply_u16(bits, Lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<u16>::lo_u32(product) < Lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem((u16::MAX as i32).wrapping_sub(Lim as i32).wrapping_add(1), Lim as i32) as u16;
            while wide_multiply::<u16>::lo_u32(product) < threshold {
                bits = FastUniformBits::<u16>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_1192e(
                    &raw mut fast_bits,
                    g,
                );
                product = wide_multiply::<u16>::multiply_u16(bits, Lim);
            }
        }
        wide_multiply::<u16>::hi_u32(product)
    }
}
