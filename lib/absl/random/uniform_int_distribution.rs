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

use crate::lib::absl::random::internal::fast_uniform_bits;
use crate::lib::absl::random::internal::fast_uniform_bits::{FastUniformBits, GENERATE_ITERS, GENERATE_SHIFT};
use crate::lib::absl::random::internal::wide_multiply::wide_multiply;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream;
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
pub struct uniform_int_distribution<IntType, T = IntType> {
    pub param: uniform_int_distribution_param_type<IntType, T>,
}

/// param_type
#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_param_type<IntType, T = IntType> {
    pub lo: IntType,
    pub range: T,
}

impl uniform_int_distribution_param_type<i8, u8> {
    #[inline]
    pub unsafe fn new(lo: i8, hi: i8) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo, range: (hi as u8).wrapping_sub(lo as u8) }
    }
}

impl uniform_int_distribution_param_type<i32, u32> {
    #[inline]
    pub unsafe fn new(lo: i32, hi: i32) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo, range: (hi as u32).wrapping_sub(lo as u32) }
    }
}

impl uniform_int_distribution_param_type<i64, usize> {
    #[inline]
    pub unsafe fn new(lo: i64, hi: i64) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo, range: (hi as usize).wrapping_sub(lo as usize) }
    }
}

impl uniform_int_distribution_param_type<isize, usize> {
    #[inline]
    pub unsafe fn new(lo: isize, hi: isize) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo, range: (hi as usize).wrapping_sub(lo as usize) }
    }
}

impl uniform_int_distribution_param_type<i16, u16> {
    #[inline]
    pub unsafe fn new(lo: i16, hi: i16) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo, range: (hi as u16).wrapping_sub(lo as u16) }
    }
}

impl uniform_int_distribution_param_type<u8> {
    #[inline]
    pub unsafe fn new(lo: u8, hi: u8) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo, range: hi.wrapping_sub(lo) }
    }
}

impl uniform_int_distribution_param_type<u32> {
    #[inline]
    pub unsafe fn new(lo: u32, hi: u32) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo, range: hi.wrapping_sub(lo) }
    }
}

impl uniform_int_distribution_param_type<u64, usize> {
    #[inline]
    pub unsafe fn new(lo: u64, hi: u64) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo, range: (hi as usize).wrapping_sub(lo as usize) }
    }
}

impl uniform_int_distribution_param_type<usize> {
    #[inline]
    pub unsafe fn new(lo: usize, hi: usize) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo, range: hi.wrapping_sub(lo) }
    }
}

impl uniform_int_distribution_param_type<u16> {
    #[inline]
    pub unsafe fn new(lo: u16, hi: u16) -> Self {
        // [rand.dist.uni.int] precondition 2
        Self { lo, range: hi.wrapping_sub(lo) }
    }
}

impl<IntType: Copy, T: Copy> uniform_int_distribution_param_type<IntType, T> {
    #[inline]
    pub unsafe fn a(self) -> IntType { self.lo }

    #[inline]
    pub unsafe fn range(self) -> T { self.range }
}

impl<IntType: Copy, T: Copy> uniform_int_distribution<IntType, T> {
    #[inline]
    pub unsafe fn new(lo: IntType, hi: IntType) -> Self
    where
        uniform_int_distribution_param_type<IntType, T>: New<IntType>,
    {
        Self { param: <uniform_int_distribution_param_type<IntType, T> as New<IntType>>::new(lo, hi) }
    }

    #[inline]
    pub unsafe fn call<URBG: Copy>(this: *mut Self, gen_: *mut URBG) -> IntType
    where
        Self: Call<URBG, IntType, T>,
    {
        // NOLINT(runtime/references)
        <Self as Call<URBG, IntType, T>>::call(this, gen_, (*this).param())
    }

    #[inline]
    pub unsafe fn param(self) -> uniform_int_distribution_param_type<IntType, T> { self.param }
}

impl uniform_int_distribution<i8, u8> {
    #[inline]
    pub unsafe fn call_with_param<URBG: Copy>(
        this: *mut Self,
        gen_: *mut URBG,
        param: uniform_int_distribution_param_type<i8, u8>,
    ) -> i8
    where
        URBG: fuzzing_mock_stream::Call,
    {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::generate_u8::<URBG>(this, gen_, param.range()) as i8)
    }
}

impl uniform_int_distribution<i32, u32> {
    #[inline]
    pub unsafe fn call_with_param<URBG: Copy>(
        this: *mut Self,
        gen_: *mut URBG,
        param: uniform_int_distribution_param_type<i32, u32>,
    ) -> i32
    where
        FastUniformBits<u32>: fast_uniform_bits::Call<URBG, u32, 0, 0>,
    {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::generate_u32::<URBG>(this, gen_, param.range()) as i32)
    }
}

impl uniform_int_distribution<i64, usize> {
    #[inline]
    pub unsafe fn call_with_param(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<i64, usize>,
    ) -> i64 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::generate::<FuzzingMockStream>(this, gen_, param.range()) as i64)
    }
}

impl uniform_int_distribution<isize, usize> {
    #[inline]
    pub unsafe fn call_with_param(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<isize, usize>,
    ) -> isize {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::generate::<FuzzingMockStream>(this, gen_, param.range()) as isize)
    }
}

impl uniform_int_distribution<i16, u16> {
    #[inline]
    pub unsafe fn call_with_param(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<i16, u16>,
    ) -> i16 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::generate_u16::<FuzzingMockStream>(this, gen_, param.range()) as i16)
    }
}

impl uniform_int_distribution<u8> {
    #[inline]
    pub unsafe fn call_with_param<URBG: Copy>(
        this: *mut Self,
        gen_: *mut URBG,
        param: uniform_int_distribution_param_type<u8>,
    ) -> u8
    where
        URBG: fuzzing_mock_stream::Call,
    {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::generate_u8::<URBG>(this, gen_, param.range()))
    }
}

impl uniform_int_distribution<u32> {
    #[inline]
    pub unsafe fn call_with_param<URBG: Copy>(
        this: *mut Self,
        gen_: *mut URBG,
        param: uniform_int_distribution_param_type<u32>,
    ) -> u32
    where
        FastUniformBits<u32>: fast_uniform_bits::Call<URBG, u32, 0, 0>,
    {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::generate_u32::<URBG>(this, gen_, param.range()))
    }
}

impl uniform_int_distribution<u64, usize> {
    #[inline]
    pub unsafe fn call_with_param(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<u64, usize>,
    ) -> u64 {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::generate::<FuzzingMockStream>(this, gen_, param.range()) as u64)
    }
}

impl uniform_int_distribution<usize> {
    #[inline]
    pub unsafe fn call_with_param<URBG: Copy>(
        this: *mut Self,
        gen_: *mut URBG,
        param: uniform_int_distribution_param_type<usize>,
    ) -> usize
    where
        URBG: fuzzing_mock_stream::Call,
    {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::generate::<URBG>(this, gen_, param.range()))
    }
}

impl uniform_int_distribution<u16> {
    #[inline]
    pub unsafe fn call_with_param<URBG: Copy>(
        this: *mut Self,
        gen_: *mut URBG,
        param: uniform_int_distribution_param_type<u16>,
    ) -> u16
    where
        URBG: fuzzing_mock_stream::Call,
    {
        // NOLINT(runtime/references)
        param.a().wrapping_add(Self::generate_u16::<URBG>(this, gen_, param.range()))
    }
}

pub trait New<IntType>: Sized {
    unsafe fn new(lo: IntType, hi: IntType) -> Self;
}

impl New<i8> for uniform_int_distribution_param_type<i8, u8> {
    #[inline(always)]
    unsafe fn new(lo: i8, hi: i8) -> Self { uniform_int_distribution_param_type::<i8, u8>::new(lo, hi) }
}

impl New<i32> for uniform_int_distribution_param_type<i32, u32> {
    #[inline(always)]
    unsafe fn new(lo: i32, hi: i32) -> Self { uniform_int_distribution_param_type::<i32, u32>::new(lo, hi) }
}

impl New<i64> for uniform_int_distribution_param_type<i64, usize> {
    #[inline(always)]
    unsafe fn new(lo: i64, hi: i64) -> Self { uniform_int_distribution_param_type::<i64, usize>::new(lo, hi) }
}

impl New<isize> for uniform_int_distribution_param_type<isize, usize> {
    #[inline(always)]
    unsafe fn new(lo: isize, hi: isize) -> Self { uniform_int_distribution_param_type::<isize, usize>::new(lo, hi) }
}

impl New<i16> for uniform_int_distribution_param_type<i16, u16> {
    #[inline(always)]
    unsafe fn new(lo: i16, hi: i16) -> Self { uniform_int_distribution_param_type::<i16, u16>::new(lo, hi) }
}

impl New<u8> for uniform_int_distribution_param_type<u8> {
    #[inline(always)]
    unsafe fn new(lo: u8, hi: u8) -> Self { <uniform_int_distribution_param_type<u8>>::new(lo, hi) }
}

impl New<u32> for uniform_int_distribution_param_type<u32> {
    #[inline(always)]
    unsafe fn new(lo: u32, hi: u32) -> Self { <uniform_int_distribution_param_type<u32>>::new(lo, hi) }
}

impl New<u64> for uniform_int_distribution_param_type<u64, usize> {
    #[inline(always)]
    unsafe fn new(lo: u64, hi: u64) -> Self { uniform_int_distribution_param_type::<u64, usize>::new(lo, hi) }
}

impl New<usize> for uniform_int_distribution_param_type<usize> {
    #[inline(always)]
    unsafe fn new(lo: usize, hi: usize) -> Self { <uniform_int_distribution_param_type<usize>>::new(lo, hi) }
}

impl New<u16> for uniform_int_distribution_param_type<u16> {
    #[inline(always)]
    unsafe fn new(lo: u16, hi: u16) -> Self { <uniform_int_distribution_param_type<u16>>::new(lo, hi) }
}

pub trait New_2<IntType>: Sized {
    unsafe fn new(lo: IntType, hi: IntType) -> Self;
}

impl<IntType: Copy, T: Copy> New_2<IntType> for uniform_int_distribution<IntType, T>
where
    uniform_int_distribution_param_type<IntType, T>: New<IntType>,
{
    #[inline(always)]
    unsafe fn new(lo: IntType, hi: IntType) -> Self { uniform_int_distribution::<IntType, T>::new(lo, hi) }
}

pub trait Call<URBG, IntType, T>: Sized {
    unsafe fn call(this: *mut Self, gen_: *mut URBG, param: uniform_int_distribution_param_type<IntType, T>)
    -> IntType;
}

impl<URBG: Copy> Call<URBG, i8, u8> for uniform_int_distribution<i8, u8>
where
    URBG: fuzzing_mock_stream::Call,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, gen_: *mut URBG, param: uniform_int_distribution_param_type<i8, u8>) -> i8 {
        uniform_int_distribution::<i8, u8>::call_with_param::<URBG>(this, gen_, param)
    }
}

impl<URBG: Copy> Call<URBG, i32, u32> for uniform_int_distribution<i32, u32>
where
    FastUniformBits<u32>: fast_uniform_bits::Call<URBG, u32, 0, 0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, gen_: *mut URBG, param: uniform_int_distribution_param_type<i32, u32>) -> i32 {
        uniform_int_distribution::<i32, u32>::call_with_param::<URBG>(this, gen_, param)
    }
}

impl Call<FuzzingMockStream, i64, usize> for uniform_int_distribution<i64, usize> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<i64, usize>,
    ) -> i64 {
        uniform_int_distribution::<i64, usize>::call_with_param(this, gen_, param)
    }
}

impl Call<FuzzingMockStream, isize, usize> for uniform_int_distribution<isize, usize> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<isize, usize>,
    ) -> isize {
        uniform_int_distribution::<isize, usize>::call_with_param(this, gen_, param)
    }
}

impl Call<FuzzingMockStream, i16, u16> for uniform_int_distribution<i16, u16> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<i16, u16>,
    ) -> i16 {
        uniform_int_distribution::<i16, u16>::call_with_param(this, gen_, param)
    }
}

impl<URBG: Copy> Call<URBG, u8, u8> for uniform_int_distribution<u8>
where
    URBG: fuzzing_mock_stream::Call,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, gen_: *mut URBG, param: uniform_int_distribution_param_type<u8>) -> u8 {
        <uniform_int_distribution<u8>>::call_with_param::<URBG>(this, gen_, param)
    }
}

impl<URBG: Copy> Call<URBG, u32, u32> for uniform_int_distribution<u32>
where
    FastUniformBits<u32>: fast_uniform_bits::Call<URBG, u32, 0, 0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, gen_: *mut URBG, param: uniform_int_distribution_param_type<u32>) -> u32 {
        <uniform_int_distribution<u32>>::call_with_param::<URBG>(this, gen_, param)
    }
}

impl Call<FuzzingMockStream, u64, usize> for uniform_int_distribution<u64, usize> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        param: uniform_int_distribution_param_type<u64, usize>,
    ) -> u64 {
        uniform_int_distribution::<u64, usize>::call_with_param(this, gen_, param)
    }
}

impl<URBG: Copy> Call<URBG, usize, usize> for uniform_int_distribution<usize>
where
    URBG: fuzzing_mock_stream::Call,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, gen_: *mut URBG, param: uniform_int_distribution_param_type<usize>) -> usize {
        <uniform_int_distribution<usize>>::call_with_param::<URBG>(this, gen_, param)
    }
}

impl<URBG: Copy> Call<URBG, u16, u16> for uniform_int_distribution<u16>
where
    URBG: fuzzing_mock_stream::Call,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, gen_: *mut URBG, param: uniform_int_distribution_param_type<u16>) -> u16 {
        <uniform_int_distribution<u16>>::call_with_param::<URBG>(this, gen_, param)
    }
}

impl<IntType: Copy> uniform_int_distribution<IntType, u8> {
    /// Generates a value in the *closed* interval [0, R]
    pub unsafe fn generate_u8<URBG: Copy>(this: *mut Self, g: *mut URBG, r: u8) -> u8
    where
        URBG: fuzzing_mock_stream::Call,
    {
        let mut fast_bits = rt::room!(FastUniformBits<u8>);
        let mut bits = FastUniformBits::<u8>::call::<URBG, 0, 0>(&raw mut fast_bits, g);
        let lim = r.wrapping_add(1);
        if (r & lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & r;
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

        let mut product = wide_multiply::<u8>::multiply(bits, lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<u8>::lo(product) < lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem(u8::MAX as i32 - lim as i32 + 1, lim as i32) as u8;
            while wide_multiply::<u8>::lo(product) < threshold {
                bits = FastUniformBits::<u8>::call::<URBG, 0, 0>(&raw mut fast_bits, g);
                product = wide_multiply::<u8>::multiply(bits, lim);
            }
        }
        wide_multiply::<u8>::hi(product)
    }
}

impl<IntType: Copy> uniform_int_distribution<IntType, u32> {
    pub unsafe fn generate_u32<URBG: Copy>(this: *mut Self, g: *mut URBG, r: u32) -> u32
    where
        FastUniformBits<u32>: fast_uniform_bits::Call<URBG, u32, 0, 0>,
    {
        let mut fast_bits = rt::room!(FastUniformBits<u32>);
        let mut bits = <FastUniformBits<u32> as fast_uniform_bits::Call<URBG, u32, 0, 0>>::call(&raw mut fast_bits, g);
        let lim = r.wrapping_add(1);
        if (r & lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & r;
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

        let mut product = wide_multiply::<u32>::multiply(bits, lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<u32>::lo(product) < lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: u32 = rt::rem(u32::MAX.wrapping_sub(lim).wrapping_add(1), lim);
            while wide_multiply::<u32>::lo(product) < threshold {
                bits = <FastUniformBits<u32> as fast_uniform_bits::Call<URBG, u32, 0, 0>>::call(&raw mut fast_bits, g);
                product = wide_multiply::<u32>::multiply(bits, lim);
            }
        }
        wide_multiply::<u32>::hi(product)
    }
}

impl<IntType: Copy> uniform_int_distribution<IntType, usize> {
    pub unsafe fn generate<URBG: Copy>(this: *mut Self, g: *mut URBG, r: usize) -> usize
    where
        URBG: fuzzing_mock_stream::Call,
    {
        let mut fast_bits = rt::room!(FastUniformBits<usize>);
        let mut bits =
            FastUniformBits::<usize>::call::<URBG, { GENERATE_ITERS }, { GENERATE_SHIFT }>(&raw mut fast_bits, g);
        let lim = r.wrapping_add(1);
        if (r & lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & r;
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

        let mut product = wide_multiply::<usize>::multiply(bits, lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<usize>::lo(product) < lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold: usize = rt::rem(usize::MAX.wrapping_sub(lim).wrapping_add(1), lim);
            while wide_multiply::<usize>::lo(product) < threshold {
                bits = FastUniformBits::<usize>::call::<URBG, { GENERATE_ITERS }, { GENERATE_SHIFT }>(
                    &raw mut fast_bits,
                    g,
                );
                product = wide_multiply::<usize>::multiply(bits, lim);
            }
        }
        wide_multiply::<usize>::hi(product)
    }
}

impl<IntType: Copy> uniform_int_distribution<IntType, u16> {
    pub unsafe fn generate_u16<URBG: Copy>(this: *mut Self, g: *mut URBG, r: u16) -> u16
    where
        URBG: fuzzing_mock_stream::Call,
    {
        let mut fast_bits = rt::room!(FastUniformBits<u16>);
        let mut bits = FastUniformBits::<u16>::call::<URBG, 0, 0>(&raw mut fast_bits, g);
        let lim = r.wrapping_add(1);
        if (r & lim) == 0 {
            // If the interval's length is a power of two range, just take the low bits.
            return bits & r;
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

        let mut product = wide_multiply::<u16>::multiply(bits, lim);
        // Two optimizations here:
        // * Rejection occurs with some probability less than 1/2, and for reasonable
        //   ranges considerably less (in particular, less than 1/(F+1)), so
        //   ABSL_PREDICT_FALSE is apt.
        // * `Lim` is an overestimate of `threshold`, and doesn't require a divide.
        if wide_multiply::<u16>::lo(product) < lim {
            // This quantity is exactly equal to `2^N % Lim`, but does not require high
            // precision calculations: `2^N % Lim` is congruent to `(2^N - Lim) % Lim`.
            // Ideally this could be expressed simply as `-X` rather than `2^N - X`, but
            // for types smaller than int, this calculation is incorrect due to integer
            // promotion rules.
            let threshold = rt::rem(u16::MAX as i32 - lim as i32 + 1, lim as i32) as u16;
            while wide_multiply::<u16>::lo(product) < threshold {
                bits = FastUniformBits::<u16>::call::<URBG, 0, 0>(&raw mut fast_bits, g);
                product = wide_multiply::<u16>::multiply(bits, lim);
            }
        }
        wide_multiply::<u16>::hi(product)
    }
}
