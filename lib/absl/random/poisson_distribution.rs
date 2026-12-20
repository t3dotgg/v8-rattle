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
// From third_party/abseil-cpp/absl/random/poisson_distribution.h

use crate::imports::{exp, log_with_x};
use crate::lib::absl::random::internal::fast_uniform_bits;
use crate::lib::absl::random::internal::fast_uniform_bits::FastUniformBits;
use crate::lib::absl::random::internal::fastmath::stirling_log_factorial;
use crate::lib::absl::random::internal::generate_real::{
    generate_real_from_bits_generate_positive_tag_f64_include_zero,
    generate_real_from_bits_generate_positive_tag_f64_no_include_zero, generate_real_from_bits_generate_signed_tag,
};
use crate::lib::tuple::NewWithMean;
use crate::test_::unittests::copies::lib::absl::random::internal::fast_uniform_bits::{
    GENERATE_ITERS, GENERATE_MIN, GENERATE_SHIFT,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

/// absl::poisson_distribution:
/// Generates discrete variates conforming to a Poisson distribution.
///   p(n) = (mean^n / n!) exp(-mean)
///
/// Depending on the parameter, the distribution selects one of the following
/// algorithms:
/// * The standard algorithm, attributed to Knuth, extended using a split method
/// for larger values
/// * The "Ratio of Uniforms as a convenient method for sampling from classical
/// discrete distributions", Stadlober, 1989.
/// http://www.sciencedirect.com/science/article/pii/0377042790903495
///
/// NOTE: param_type.mean() is a double, which permits values larger than
/// poisson_distribution<IntType>::max(), however this should be avoided and
/// the distribution results are limited to the max() value.
///
/// The goals of this implementation are to provide good performance while still
/// being thread-safe: This limits the implementation to not using lgamma
/// provided by <math.h>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution<IntType> {
    pub param: poisson_distribution_param_type<IntType>,
    pub fast_u64: FastUniformBits<usize>,
    pub _of: std::marker::PhantomData<IntType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_param_type<IntType> {
    pub mean: f64,
    /// e ^ -mean_
    pub emu: f64,
    /// ln(mean)
    pub lmu: f64,
    pub s: f64,
    pub log_k: f64,
    pub split: i32,
    pub _of: std::marker::PhantomData<IntType>,
}

impl<IntType: Copy> poisson_distribution<IntType> {
    #[inline]
    pub unsafe fn new(mean: f64) -> Self {
        Self {
            param: poisson_distribution_param_type::<IntType>::new(mean),
            fast_u64: rt::room!(FastUniformBits<usize>),
            _of: std::marker::PhantomData,
        }
    }

    /// generating functions
    #[inline]
    pub unsafe fn call<URBG: Copy>(this: *mut Self, g: *mut URBG) -> IntType
    where
        Self: Call<URBG, IntType>,
    {
        // NOLINT(runtime/references)
        <Self as Call<URBG, IntType>>::call(this, g, &raw const (*this).param)
    }
}

impl poisson_distribution<i8> {
    #[inline]
    pub unsafe fn max(this: *const Self) -> i8 { i8::MAX }

    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<i8>,
    ) -> i8 {
        if (*p).split != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: i8 = 0;
            let mut split = (*p).split;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= generate_real_from_bits_generate_positive_tag_f64_include_zero(
                        FastUniformBits::<usize>::call::<
                            FuzzingMockStream,
                            { GENERATE_MIN },
                            { GENERATE_ITERS },
                            { GENERATE_SHIFT },
                        >(&raw mut (*this).fast_u64, g),
                        0,
                    ); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split -= 1;
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ uniform(0, 1), v ~ uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean + 0.5;
        loop {
            let u = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(0, 1)
            let v = generate_real_from_bits_generate_signed_tag(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                stirling_log_factorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_with_x(u) + (*p).log_k + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_i8(x) };
            }
        }
    }
}

impl poisson_distribution<i32> {
    #[inline]
    pub unsafe fn max(this: *const Self) -> i32 { i32::MAX }
}

impl poisson_distribution<i64> {
    #[inline]
    pub unsafe fn max(this: *const Self) -> i64 { i64::MAX }

    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<i64>,
    ) -> i64 {
        if (*p).split != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: i64 = 0;
            let mut split = (*p).split;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= generate_real_from_bits_generate_positive_tag_f64_include_zero(
                        FastUniformBits::<usize>::call::<
                            FuzzingMockStream,
                            { GENERATE_MIN },
                            { GENERATE_ITERS },
                            { GENERATE_SHIFT },
                        >(&raw mut (*this).fast_u64, g),
                        0,
                    ); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split -= 1;
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ uniform(0, 1), v ~ uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean + 0.5;
        loop {
            let u = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(0, 1)
            let v = generate_real_from_bits_generate_signed_tag(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                stirling_log_factorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_with_x(u) + (*p).log_k + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_i64(x) };
            }
        }
    }
}

impl poisson_distribution<isize> {
    #[inline]
    pub unsafe fn max(this: *const Self) -> isize { isize::MAX }

    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<isize>,
    ) -> isize {
        if (*p).split != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: isize = 0;
            let mut split = (*p).split;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= generate_real_from_bits_generate_positive_tag_f64_include_zero(
                        FastUniformBits::<usize>::call::<
                            FuzzingMockStream,
                            { GENERATE_MIN },
                            { GENERATE_ITERS },
                            { GENERATE_SHIFT },
                        >(&raw mut (*this).fast_u64, g),
                        0,
                    ); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split -= 1;
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ uniform(0, 1), v ~ uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean + 0.5;
        loop {
            let u = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(0, 1)
            let v = generate_real_from_bits_generate_signed_tag(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                stirling_log_factorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_with_x(u) + (*p).log_k + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_isize(x) };
            }
        }
    }
}

impl poisson_distribution<i16> {
    #[inline]
    pub unsafe fn max(this: *const Self) -> i16 { i16::MAX }

    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<i16>,
    ) -> i16 {
        if (*p).split != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: i16 = 0;
            let mut split = (*p).split;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= generate_real_from_bits_generate_positive_tag_f64_include_zero(
                        FastUniformBits::<usize>::call::<
                            FuzzingMockStream,
                            { GENERATE_MIN },
                            { GENERATE_ITERS },
                            { GENERATE_SHIFT },
                        >(&raw mut (*this).fast_u64, g),
                        0,
                    ); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split -= 1;
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ uniform(0, 1), v ~ uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean + 0.5;
        loop {
            let u = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(0, 1)
            let v = generate_real_from_bits_generate_signed_tag(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                stirling_log_factorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_with_x(u) + (*p).log_k + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_i16(x) };
            }
        }
    }
}

impl poisson_distribution<u8> {
    #[inline]
    pub unsafe fn max(this: *const Self) -> u8 { u8::MAX }

    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<u8>,
    ) -> u8 {
        if (*p).split != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: u8 = 0;
            let mut split = (*p).split;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= generate_real_from_bits_generate_positive_tag_f64_include_zero(
                        FastUniformBits::<usize>::call::<
                            FuzzingMockStream,
                            { GENERATE_MIN },
                            { GENERATE_ITERS },
                            { GENERATE_SHIFT },
                        >(&raw mut (*this).fast_u64, g),
                        0,
                    ); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split -= 1;
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ uniform(0, 1), v ~ uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean + 0.5;
        loop {
            let u = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(0, 1)
            let v = generate_real_from_bits_generate_signed_tag(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                stirling_log_factorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_with_x(u) + (*p).log_k + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_u8(x) };
            }
        }
    }
}

impl poisson_distribution<u32> {
    #[inline]
    pub unsafe fn max(this: *const Self) -> u32 { u32::MAX }

    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<u32>,
    ) -> u32 {
        if (*p).split != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: u32 = 0;
            let mut split = (*p).split;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= generate_real_from_bits_generate_positive_tag_f64_include_zero(
                        FastUniformBits::<usize>::call::<
                            FuzzingMockStream,
                            { GENERATE_MIN },
                            { GENERATE_ITERS },
                            { GENERATE_SHIFT },
                        >(&raw mut (*this).fast_u64, g),
                        0,
                    ); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split -= 1;
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ uniform(0, 1), v ~ uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean + 0.5;
        loop {
            let u = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(0, 1)
            let v = generate_real_from_bits_generate_signed_tag(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                stirling_log_factorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_with_x(u) + (*p).log_k + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_u32(x) };
            }
        }
    }
}

impl poisson_distribution<u64> {
    #[inline]
    pub unsafe fn max(this: *const Self) -> u64 { u64::MAX }

    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<u64>,
    ) -> u64 {
        if (*p).split != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: u64 = 0;
            let mut split = (*p).split;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= generate_real_from_bits_generate_positive_tag_f64_include_zero(
                        FastUniformBits::<usize>::call::<
                            FuzzingMockStream,
                            { GENERATE_MIN },
                            { GENERATE_ITERS },
                            { GENERATE_SHIFT },
                        >(&raw mut (*this).fast_u64, g),
                        0,
                    ); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split -= 1;
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ uniform(0, 1), v ~ uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean + 0.5;
        loop {
            let u = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(0, 1)
            let v = generate_real_from_bits_generate_signed_tag(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                stirling_log_factorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_with_x(u) + (*p).log_k + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_u64(x) };
            }
        }
    }
}

impl poisson_distribution<usize> {
    #[inline]
    pub unsafe fn max(this: *const Self) -> usize { usize::MAX }

    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<usize>,
    ) -> usize {
        if (*p).split != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: usize = 0;
            let mut split = (*p).split;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= generate_real_from_bits_generate_positive_tag_f64_include_zero(
                        FastUniformBits::<usize>::call::<
                            FuzzingMockStream,
                            { GENERATE_MIN },
                            { GENERATE_ITERS },
                            { GENERATE_SHIFT },
                        >(&raw mut (*this).fast_u64, g),
                        0,
                    ); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split -= 1;
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ uniform(0, 1), v ~ uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean + 0.5;
        loop {
            let u = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(0, 1)
            let v = generate_real_from_bits_generate_signed_tag(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                stirling_log_factorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_with_x(u) + (*p).log_k + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_usize(x) };
            }
        }
    }
}

impl poisson_distribution<u16> {
    #[inline]
    pub unsafe fn max(this: *const Self) -> u16 { u16::MAX }

    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<u16>,
    ) -> u16 {
        if (*p).split != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: u16 = 0;
            let mut split = (*p).split;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= generate_real_from_bits_generate_positive_tag_f64_include_zero(
                        FastUniformBits::<usize>::call::<
                            FuzzingMockStream,
                            { GENERATE_MIN },
                            { GENERATE_ITERS },
                            { GENERATE_SHIFT },
                        >(&raw mut (*this).fast_u64, g),
                        0,
                    ); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split -= 1;
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ uniform(0, 1), v ~ uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean + 0.5;
        loop {
            let u = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(0, 1)
            let v = generate_real_from_bits_generate_signed_tag(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                stirling_log_factorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_with_x(u) + (*p).log_k + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_u16(x) };
            }
        }
    }
}

impl<IntType: Copy> NewWithMean for poisson_distribution<IntType> {
    #[inline(always)]
    unsafe fn new(mean: f64) -> Self { poisson_distribution::<IntType>::new(mean) }
}

pub trait Call<URBG, IntType>: Sized {
    unsafe fn call(this: *mut Self, g: *mut URBG, p: *const poisson_distribution_param_type<IntType>) -> IntType;
}

impl<IntType: Copy> poisson_distribution_param_type<IntType> {
    // -----------------------------------------------------------------------------
    // Implementation details follow
    // -----------------------------------------------------------------------------

    pub unsafe fn new(mean: f64) -> Self {
        let mut this = Self { mean, emu: 0.0, lmu: 0.0, s: 0.0, log_k: 0.0, split: 0, _of: std::marker::PhantomData };
        // As a defensive measure, avoid large values of the mean.  The rejection
        // algorithm used does not support very large values well.  It my be worth
        // changing algorithms to better deal with these cases.
        if this.mean < 1e01 {
            // For small lambda, use the knuth method.
            this.split = 1;
            this.emu = exp(-this.mean);
        } else if this.mean <= 5e01 {
            // Use split-knuth method.
            this.split = 1i32.wrapping_add(rt::f64_to_i32(this.mean / 10.0));
            this.emu = exp(-this.mean / this.split as f64);
        } else {
            // Use ratio of uniforms method.
            let _2_e: f64 = 0.7357588823428846;
            let sa: f64 = 0.4494580810294493;
            this.lmu = log_with_x(this.mean);
            let a = this.mean + 0.5;
            this.s = sa + rt::math::sqrt(_2_e * a);
            let mode: f64 = rt::math::ceil(this.mean) - 1.0;
            this.log_k = this.lmu * mode - stirling_log_factorial(mode);
        }
        this
    }
}

impl poisson_distribution<i32> {
    pub unsafe fn call_with_p<URBG: Copy>(
        this: *mut Self,
        g: *mut URBG,
        p: *const poisson_distribution_param_type<i32>,
    ) -> i32
    where
        URBG: fast_uniform_bits::Call,
    {
        if (*p).split != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: i32 = 0;
            let mut split = (*p).split;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= generate_real_from_bits_generate_positive_tag_f64_include_zero(
                        FastUniformBits::<usize>::call::<URBG, { GENERATE_MIN }, { GENERATE_ITERS }, { GENERATE_SHIFT }>(
                            &raw mut (*this).fast_u64,
                            g,
                        ),
                        0,
                    ); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split -= 1;
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ uniform(0, 1), v ~ uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean + 0.5;
        loop {
            let u = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<URBG, { GENERATE_MIN }, { GENERATE_ITERS }, { GENERATE_SHIFT }>(
                    &raw mut (*this).fast_u64,
                    g,
                ),
                0,
            ); // U(0, 1)
            let v = generate_real_from_bits_generate_signed_tag(
                FastUniformBits::<usize>::call::<URBG, { GENERATE_MIN }, { GENERATE_ITERS }, { GENERATE_SHIFT }>(
                    &raw mut (*this).fast_u64,
                    g,
                ),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                stirling_log_factorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_with_x(u) + (*p).log_k + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > poisson_distribution::<i32>::max(this) as f64 {
                    poisson_distribution::<i32>::max(this)
                } else {
                    rt::f64_to_i32(x)
                };
            }
        }
    }
}

impl Call<FuzzingMockStream, i8> for poisson_distribution<i8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, g: *mut FuzzingMockStream, p: *const poisson_distribution_param_type<i8>) -> i8 {
        poisson_distribution::<i8>::call_with_p(this, g, p)
    }
}

impl<URBG: Copy> Call<URBG, i32> for poisson_distribution<i32>
where
    URBG: fast_uniform_bits::Call,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, g: *mut URBG, p: *const poisson_distribution_param_type<i32>) -> i32 {
        poisson_distribution::<i32>::call_with_p::<URBG>(this, g, p)
    }
}

rt::forward!(poisson_distribution<i64> as Call<FuzzingMockStream, i64>: call(this: *mut Self, g: *mut FuzzingMockStream, p: *const poisson_distribution_param_type<i64>) -> i64 = poisson_distribution::<i64>::call_with_p);
rt::forward!(poisson_distribution<isize> as Call<FuzzingMockStream, isize>: call(this: *mut Self, g: *mut FuzzingMockStream, p: *const poisson_distribution_param_type<isize>) -> isize = poisson_distribution::<isize>::call_with_p);
rt::forward!(poisson_distribution<i16> as Call<FuzzingMockStream, i16>: call(this: *mut Self, g: *mut FuzzingMockStream, p: *const poisson_distribution_param_type<i16>) -> i16 = poisson_distribution::<i16>::call_with_p);
rt::forward!(poisson_distribution<u8> as Call<FuzzingMockStream, u8>: call(this: *mut Self, g: *mut FuzzingMockStream, p: *const poisson_distribution_param_type<u8>) -> u8 = poisson_distribution::<u8>::call_with_p);
rt::forward!(poisson_distribution<u32> as Call<FuzzingMockStream, u32>: call(this: *mut Self, g: *mut FuzzingMockStream, p: *const poisson_distribution_param_type<u32>) -> u32 = poisson_distribution::<u32>::call_with_p);
rt::forward!(poisson_distribution<u64> as Call<FuzzingMockStream, u64>: call(this: *mut Self, g: *mut FuzzingMockStream, p: *const poisson_distribution_param_type<u64>) -> u64 = poisson_distribution::<u64>::call_with_p);
rt::forward!(poisson_distribution<usize> as Call<FuzzingMockStream, usize>: call(this: *mut Self, g: *mut FuzzingMockStream, p: *const poisson_distribution_param_type<usize>) -> usize = poisson_distribution::<usize>::call_with_p);
rt::forward!(poisson_distribution<u16> as Call<FuzzingMockStream, u16>: call(this: *mut Self, g: *mut FuzzingMockStream, p: *const poisson_distribution_param_type<u16>) -> u16 = poisson_distribution::<u16>::call_with_p);
