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

use crate::imports::{exp, log_f64};
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::internal::fast_uniform_bits::FastUniformBits;
use crate::lib::third_party::abseil_cpp::absl::random::internal::fastmath::StirlingLogFactorial;
use crate::lib::third_party::abseil_cpp::absl::random::internal::generate_real::{
    GenerateRealFromBits_f64_GeneratePositiveTag_0, GenerateRealFromBits_f64_GeneratePositiveTag_1,
    GenerateRealFromBits_f64_GenerateSignedTag_0,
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
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution<IntType> {
    pub param_: poisson_distribution_param_type<IntType>,
    pub fast_u64_: FastUniformBits<usize>,
    pub _of: std::marker::PhantomData<IntType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_param_type<IntType> {
    pub mean_: f64,
    /// e ^ -mean_
    pub emu_: f64,
    /// ln(mean_)
    pub lmu_: f64,
    pub s_: f64,
    pub log_k_: f64,
    pub split_: i32,
    pub _of: std::marker::PhantomData<IntType>,
}

impl<IntType: Copy> poisson_distribution<IntType> {
    #[inline]
    pub unsafe fn new(mean: f64) -> Self {
        Self {
            param_: poisson_distribution_param_type::<IntType>::new(mean),
            fast_u64_: rt::room!(FastUniformBits<usize>),
            _of: std::marker::PhantomData,
        }
    }
}

impl poisson_distribution<i8> {
    /// generating functions
    #[inline]
    pub unsafe fn call(this: *mut Self, g: *mut FuzzingMockStream) -> i8 {
        // NOLINT(runtime/references)
        Self::call_param_type_ref(this, g, &raw const (*this).param_)
    }

    #[inline]
    pub unsafe fn absl_max_const_40f27(this: *const Self) -> i8 { i8::MAX }

    pub unsafe fn call_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<i8>,
    ) -> i8 {
        if (*p).split_ != 0 {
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
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(&raw mut (*this).fast_u64_, g), 0); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(0, 1)
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::absl_max_const_40f27(this) as f64 {
                    Self::absl_max_const_40f27(this)
                } else {
                    rt::f64_to_i8(x)
                };
            }
        }
    }
}

impl poisson_distribution<i32> {
    #[inline]
    pub unsafe fn call_BitGenRef(this: *mut Self, g: *mut BitGenRef) -> i32 {
        // NOLINT(runtime/references)
        Self::call_BitGenRef_param_type_ref(this, g, &raw const (*this).param_)
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_100_52111(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> i32 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_46d54(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_max_const_c1bcb(this: *const Self) -> i32 { i32::MAX }

    pub unsafe fn call_BitGenRef_param_type_ref(
        this: *mut Self,
        g: *mut BitGenRef,
        p: *const poisson_distribution_param_type<i32>,
    ) -> i32 {
        if (*p).split_ != 0 {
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
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(
                        FastUniformBits::<usize>::random_internal_call_BitGenRef_BitGenRef_ref_122_a8f79(
                            &raw mut (*this).fast_u64_,
                            g,
                        ),
                        0,
                    ); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_BitGenRef_BitGenRef_ref_122_a8f79(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(0, 1)
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::<usize>::random_internal_call_BitGenRef_BitGenRef_ref_122_a8f79(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::absl_max_const_c1bcb(this) as f64 {
                    Self::absl_max_const_c1bcb(this)
                } else {
                    rt::f64_to_i32(x)
                };
            }
        }
    }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_46d54(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<i32>,
    ) -> i32 {
        if (*p).split_ != 0 {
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
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(&raw mut (*this).fast_u64_, g), 0); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(0, 1)
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::absl_max_const_c1bcb(this) as f64 {
                    Self::absl_max_const_c1bcb(this)
                } else {
                    rt::f64_to_i32(x)
                };
            }
        }
    }
}

impl poisson_distribution<i64> {
    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_100_b67e2(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> i64 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_28c67(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_max_const_beb5e(this: *const Self) -> i64 { i64::MAX }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_28c67(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<i64>,
    ) -> i64 {
        if (*p).split_ != 0 {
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
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(&raw mut (*this).fast_u64_, g), 0); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(0, 1)
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::absl_max_const_beb5e(this) as f64 {
                    Self::absl_max_const_beb5e(this)
                } else {
                    rt::f64_to_i64(x)
                };
            }
        }
    }
}

impl poisson_distribution<isize> {
    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_100_4eb4a(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> isize {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_ba545(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_max_const_b2a60(this: *const Self) -> isize { isize::MAX }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_ba545(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<isize>,
    ) -> isize {
        if (*p).split_ != 0 {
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
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(&raw mut (*this).fast_u64_, g), 0); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(0, 1)
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::absl_max_const_b2a60(this) as f64 {
                    Self::absl_max_const_b2a60(this)
                } else {
                    rt::f64_to_isize(x)
                };
            }
        }
    }
}

impl poisson_distribution<i16> {
    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_100_9f953(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> i16 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_02a33(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_max_const_f5c7f(this: *const Self) -> i16 { i16::MAX }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_02a33(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<i16>,
    ) -> i16 {
        if (*p).split_ != 0 {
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
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(&raw mut (*this).fast_u64_, g), 0); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(0, 1)
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::absl_max_const_f5c7f(this) as f64 {
                    Self::absl_max_const_f5c7f(this)
                } else {
                    rt::f64_to_i16(x)
                };
            }
        }
    }
}

impl poisson_distribution<u8> {
    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_100_6566c(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> u8 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_a7c69(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_max_const_52176(this: *const Self) -> u8 { u8::MAX }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_a7c69(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<u8>,
    ) -> u8 {
        if (*p).split_ != 0 {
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
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(&raw mut (*this).fast_u64_, g), 0); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(0, 1)
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::absl_max_const_52176(this) as f64 {
                    Self::absl_max_const_52176(this)
                } else {
                    rt::f64_to_u8(x)
                };
            }
        }
    }
}

impl poisson_distribution<u32> {
    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_100_4c52c(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> u32 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_576f1(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_max_const_4b1cc(this: *const Self) -> u32 { u32::MAX }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_576f1(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<u32>,
    ) -> u32 {
        if (*p).split_ != 0 {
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
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(&raw mut (*this).fast_u64_, g), 0); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(0, 1)
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::absl_max_const_4b1cc(this) as f64 {
                    Self::absl_max_const_4b1cc(this)
                } else {
                    rt::f64_to_u32(x)
                };
            }
        }
    }
}

impl poisson_distribution<u64> {
    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_100_6335f(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> u64 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_86c81(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_max_const_25d07(this: *const Self) -> u64 { u64::MAX }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_86c81(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<u64>,
    ) -> u64 {
        if (*p).split_ != 0 {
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
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(&raw mut (*this).fast_u64_, g), 0); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(0, 1)
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::absl_max_const_25d07(this) as f64 {
                    Self::absl_max_const_25d07(this)
                } else {
                    rt::f64_to_u64(x)
                };
            }
        }
    }
}

impl poisson_distribution<usize> {
    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_100_e054f(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> usize {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_1e4d0(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_max_const_d65af(this: *const Self) -> usize { usize::MAX }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_1e4d0(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<usize>,
    ) -> usize {
        if (*p).split_ != 0 {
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
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(&raw mut (*this).fast_u64_, g), 0); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(0, 1)
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::absl_max_const_d65af(this) as f64 {
                    Self::absl_max_const_d65af(this)
                } else {
                    rt::f64_to_usize(x)
                };
            }
        }
    }
}

impl poisson_distribution<u16> {
    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_100_cb909(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> u16 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_3ed8e(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_max_const_78c98(this: *const Self) -> u16 { u16::MAX }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_168_3ed8e(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type<u16>,
    ) -> u16 {
        if (*p).split_ != 0 {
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
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(&raw mut (*this).fast_u64_, g), 0); // U(-1, 0)
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(0, 1)
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            ); // U(-1, 1)
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                // f(negative) = 0
                continue;
            }
            let rhs = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                // f(x)/k >= u^2
                return if x > Self::absl_max_const_78c98(this) as f64 {
                    Self::absl_max_const_78c98(this)
                } else {
                    rt::f64_to_u16(x)
                };
            }
        }
    }
}

impl<IntType: Copy> poisson_distribution_param_type<IntType> {
    // -----------------------------------------------------------------------------
    // Implementation details follow
    // -----------------------------------------------------------------------------

    pub unsafe fn new(mean: f64) -> Self {
        let mut this =
            Self { mean_: mean, emu_: 0.0, lmu_: 0.0, s_: 0.0, log_k_: 0.0, split_: 0, _of: std::marker::PhantomData };
        // As a defensive measure, avoid large values of the mean.  The rejection
        // algorithm used does not support very large values well.  It my be worth
        // changing algorithms to better deal with these cases.
        if this.mean_ < 1e01 {
            // For small lambda, use the knuth method.
            this.split_ = 1;
            this.emu_ = exp(-this.mean_);
        } else if this.mean_ <= 5e01 {
            // Use split-knuth method.
            this.split_ = 1i32.wrapping_add(rt::f64_to_i32(this.mean_ / 10.0));
            this.emu_ = exp(-this.mean_ / this.split_ as f64);
        } else {
            // Use ratio of uniforms method.
            let k2E: f64 = 0.7357588823428846;
            let kSA: f64 = 0.4494580810294493;
            this.lmu_ = log_f64(this.mean_);
            let a = this.mean_ + 0.5;
            this.s_ = kSA + rt::math::sqrt(k2E * a);
            let mode: f64 = rt::math::ceil(this.mean_) - 1.0;
            this.log_k_ = this.lmu_ * mode - StirlingLogFactorial(mode);
        }
        this
    }
}
