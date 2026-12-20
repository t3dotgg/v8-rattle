// Copyright 2019 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/random/internal/uniform_helper.h

use crate::imports::nextafter;
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::third_party::abseil_cpp::absl::random::uniform_int_distribution::{
    absl_uniform_int_distribution_i8_e3019, uniform_int_distribution, uniform_int_distribution_u16,
    uniform_int_distribution_u32, uniform_int_distribution_u8, uniform_int_distribution_usize,
};
use crate::lib::third_party::abseil_cpp::absl::random::uniform_real_distribution::uniform_real_distribution;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntervalClosedClosedTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntervalClosedOpenTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntervalOpenClosedTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntervalOpenOpenTag {
    pub _empty: u8,
}

// The functions
//    uniform_lower_bound(tag, a, b)
// and
//    uniform_upper_bound(tag, a, b)
// are used as implementation-details for absl::Uniform().
//
// Conceptually,
//    [a, b] == [uniform_lower_bound(IntervalClosedClosed, a, b),
//               uniform_upper_bound(IntervalClosedClosed, a, b)]
//    (a, b) == [uniform_lower_bound(IntervalOpenOpen, a, b),
//               uniform_upper_bound(IntervalOpenOpen, a, b)]
//    [a, b) == [uniform_lower_bound(IntervalClosedOpen, a, b),
//               uniform_upper_bound(IntervalClosedOpen, a, b)]
//    (a, b] == [uniform_lower_bound(IntervalOpenClosed, a, b),
//               uniform_upper_bound(IntervalOpenClosed, a, b)]
//
pub unsafe fn uniform_lower_bound_i8_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, a: i8, p3: i8) -> i8 {
    (if a < i8::MAX { (a as i32).wrapping_add(1) } else { a as i32 }) as i8
}

pub unsafe fn uniform_lower_bound_i32_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, a: i32, p3: i32) -> i32 {
    if a < i32::MAX { a.wrapping_add(1) } else { a }
}

pub unsafe fn uniform_lower_bound_u8_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, a: u8, p3: u8) -> u8 {
    (if a < u8::MAX { (a as i32).wrapping_add(1) } else { a as i32 }) as u8
}

pub unsafe fn uniform_lower_bound_u32_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, a: u32, p3: u32) -> u32 {
    if a < u32::MAX { a.wrapping_add(1) } else { a }
}

pub unsafe fn uniform_lower_bound_u16_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, a: u16, p3: u16) -> u16 {
    (if a < u16::MAX { (a as i32).wrapping_add(1) } else { a as i32 }) as u16
}

pub unsafe fn uniform_lower_bound_f64_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, a: f64, b: f64) -> f64 {
    nextafter(a, b)
}

pub unsafe fn uniform_lower_bound_i8_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, a: i8, p3: i8) -> i8 { a }

pub unsafe fn uniform_lower_bound_i8_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, a: i8, p3: i8) -> i8 { a }

pub unsafe fn uniform_lower_bound_f64_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, a: f64, p3: f64) -> f64 { a }

pub unsafe fn uniform_lower_bound_i32_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, a: i32, p3: i32) -> i32 { a }

pub unsafe fn uniform_lower_bound_i32_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, a: i32, p3: i32) -> i32 { a }

pub unsafe fn uniform_lower_bound_u8_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, a: u8, p3: u8) -> u8 { a }

pub unsafe fn uniform_lower_bound_u8_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, a: u8, p3: u8) -> u8 { a }

pub unsafe fn uniform_lower_bound_u32_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, a: u32, p3: u32) -> u32 { a }

pub unsafe fn uniform_lower_bound_u32_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, a: u32, p3: u32) -> u32 { a }

pub unsafe fn uniform_lower_bound_usize_IntervalClosedClosedTag(
    p1: IntervalClosedClosedTag,
    a: usize,
    p3: usize,
) -> usize {
    a
}

pub unsafe fn uniform_lower_bound_usize_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, a: usize, p3: usize) -> usize {
    a
}

pub unsafe fn uniform_lower_bound_u16_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, a: u16, p3: u16) -> u16 { a }

pub unsafe fn uniform_lower_bound_u16_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, a: u16, p3: u16) -> u16 { a }

pub unsafe fn uniform_upper_bound_i8_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, p2: i8, b: i8) -> i8 {
    (if b > i8::MIN { (b as i32).wrapping_sub(1) } else { b as i32 }) as i8
}

pub unsafe fn uniform_upper_bound_i32_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, p2: i32, b: i32) -> i32 {
    if b > i32::MIN { b.wrapping_sub(1) } else { b }
}

pub unsafe fn uniform_upper_bound_u8_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, p2: u8, b: u8) -> u8 {
    (if b > u8::MIN { (b as i32).wrapping_sub(1) } else { b as i32 }) as u8
}

pub unsafe fn uniform_upper_bound_u32_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, p2: u32, b: u32) -> u32 {
    if b > u32::MIN { b.wrapping_sub(1) } else { b }
}

pub unsafe fn uniform_upper_bound_usize_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, p2: usize, b: usize) -> usize {
    if b > usize::MIN { b.wrapping_sub(1) } else { b }
}

pub unsafe fn uniform_upper_bound_u16_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, p2: u16, b: u16) -> u16 {
    (if b > u16::MIN { (b as i32).wrapping_sub(1) } else { b as i32 }) as u16
}

pub unsafe fn uniform_upper_bound_f64_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, p2: f64, b: f64) -> f64 { b }

pub unsafe fn uniform_upper_bound_i8_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, p2: i8, b: i8) -> i8 { b }

pub unsafe fn uniform_upper_bound_i8_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, p2: i8, b: i8) -> i8 { b }

pub unsafe fn uniform_upper_bound_i32_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, p2: i32, b: i32) -> i32 { b }

pub unsafe fn uniform_upper_bound_i32_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, p2: i32, b: i32) -> i32 { b }

pub unsafe fn uniform_upper_bound_u8_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, p2: u8, b: u8) -> u8 { b }

pub unsafe fn uniform_upper_bound_u8_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, p2: u8, b: u8) -> u8 { b }

pub unsafe fn uniform_upper_bound_u32_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, p2: u32, b: u32) -> u32 { b }

pub unsafe fn uniform_upper_bound_u32_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, p2: u32, b: u32) -> u32 { b }

pub unsafe fn uniform_upper_bound_usize_IntervalClosedClosedTag(
    p1: IntervalClosedClosedTag,
    p2: usize,
    b: usize,
) -> usize {
    b
}

pub unsafe fn uniform_upper_bound_u16_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, p2: u16, b: u16) -> u16 { b }

pub unsafe fn uniform_upper_bound_u16_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, p2: u16, b: u16) -> u16 { b }

pub unsafe fn uniform_upper_bound_f64_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, p2: f64, b: f64) -> f64 {
    nextafter(b, f64::MAX)
}

// Returns whether the bounds are valid for the underlying distribution.
// Inputs must have already been resolved via uniform_*_bound calls.
//
// The c++ standard constraints in [rand.dist.uni.int] are listed as:
//    requires: lo <= hi.
//
// In the uniform_int_distrubtion, {lo, hi} are closed, closed. Thus:
// [0, 0] is legal.
// [0, 0) is not legal, but [0, 1) is, which translates to [0, 0].
// (0, 1) is not legal, but (0, 2) is, which translates to [1, 1].
// (0, 0] is not legal, but (0, 1] is, which translates to [1, 1].
//
// The c++ standard constraints in [rand.dist.uni.real] are listed as:
//    requires: lo <= hi.
//    requires: (hi - lo) <= numeric_limits<T>::max()
//
// In the uniform_real_distribution, {lo, hi} are closed, open, Thus:
// [0, 0] is legal, which is [0, 0+epsilon).
// [0, 0) is legal.
// (0, 0) is not legal, but (0-epsilon, 0+epsilon) is.
// (0, 0] is not legal, but (0, 0+epsilon] is.
//
pub unsafe fn is_uniform_range_valid_f64(a: f64, b: f64) -> bool { a <= b && isfinite_f64(b - a) }

pub unsafe fn is_uniform_range_valid_i8(a: i8, b: i8) -> bool { a <= b }

pub unsafe fn is_uniform_range_valid_i32(a: i32, b: i32) -> bool { a <= b }

pub unsafe fn is_uniform_range_valid_u8(a: u8, b: u8) -> bool { a <= b }

pub unsafe fn is_uniform_range_valid_u32(a: u32, b: u32) -> bool { a <= b }

pub unsafe fn is_uniform_range_valid_usize(a: usize, b: usize) -> bool { a <= b }

pub unsafe fn is_uniform_range_valid_u16(a: u16, b: u16) -> bool { a <= b }

// UniformDistributionWrapper is used as the underlying distribution type
// by the absl::Uniform template function. It selects the proper Abseil
// uniform distribution and provides constructor overloads that match the
// expected parameter order as well as adjusting distribution bounds based
// on the tag.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformDistributionWrapper_i8 {
    pub base: absl_uniform_int_distribution_i8_e3019,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformDistributionWrapper_f64 {
    pub base: uniform_real_distribution,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformDistributionWrapper_i32 {
    pub base: uniform_int_distribution,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformDistributionWrapper_u8 {
    pub base: uniform_int_distribution_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformDistributionWrapper_u32 {
    pub base: uniform_int_distribution_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformDistributionWrapper_usize {
    pub base: uniform_int_distribution_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformDistributionWrapper_u16 {
    pub base: uniform_int_distribution_u16,
}

impl UniformDistributionWrapper_i8 {
    #[inline]
    pub unsafe fn new_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, lo: i8, hi: i8) -> Self {
        Self {
            base: absl_uniform_int_distribution_i8_e3019::new(
                uniform_lower_bound_i8_IntervalClosedClosedTag(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_i8_IntervalClosedClosedTag(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, lo: i8, hi: i8) -> Self {
        Self {
            base: absl_uniform_int_distribution_i8_e3019::new(
                uniform_lower_bound_i8_IntervalClosedOpenTag(IntervalClosedOpenTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_i8_IntervalClosedOpenTag(IntervalClosedOpenTag { _empty: 0 }, lo, hi),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, lo: i8, hi: i8) -> Self {
        Self {
            base: absl_uniform_int_distribution_i8_e3019::new(
                uniform_lower_bound_i8_IntervalOpenClosedTag(IntervalOpenClosedTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_i8_IntervalOpenClosedTag(IntervalOpenClosedTag { _empty: 0 }, lo, hi),
            ),
        }
    }
}

impl UniformDistributionWrapper_f64 {
    #[inline]
    pub unsafe fn new_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, lo: f64, hi: f64) -> Self {
        Self {
            base: uniform_real_distribution::new_f64(
                uniform_lower_bound_f64_IntervalClosedOpenTag(IntervalClosedOpenTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_f64_IntervalClosedOpenTag(IntervalClosedOpenTag { _empty: 0 }, lo, hi),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, lo: f64, hi: f64) -> Self {
        Self {
            base: uniform_real_distribution::new_f64(
                uniform_lower_bound_f64_IntervalOpenClosedTag(IntervalOpenClosedTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_f64_IntervalOpenClosedTag(IntervalOpenClosedTag { _empty: 0 }, lo, hi),
            ),
        }
    }
}

impl UniformDistributionWrapper_i32 {
    #[inline]
    pub unsafe fn new_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, lo: i32, hi: i32) -> Self {
        Self {
            base: uniform_int_distribution::new(
                uniform_lower_bound_i32_IntervalClosedClosedTag(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_i32_IntervalClosedClosedTag(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, lo: i32, hi: i32) -> Self {
        Self {
            base: uniform_int_distribution::new(
                uniform_lower_bound_i32_IntervalClosedOpenTag(IntervalClosedOpenTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_i32_IntervalClosedOpenTag(IntervalClosedOpenTag { _empty: 0 }, lo, hi),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, lo: i32, hi: i32) -> Self {
        Self {
            base: uniform_int_distribution::new(
                uniform_lower_bound_i32_IntervalOpenClosedTag(IntervalOpenClosedTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_i32_IntervalOpenClosedTag(IntervalOpenClosedTag { _empty: 0 }, lo, hi),
            ),
        }
    }
}

impl UniformDistributionWrapper_u8 {
    #[inline]
    pub unsafe fn new_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, lo: u8, hi: u8) -> Self {
        Self {
            base: uniform_int_distribution_u8::new(
                uniform_lower_bound_u8_IntervalClosedClosedTag(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_u8_IntervalClosedClosedTag(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, lo: u8, hi: u8) -> Self {
        Self {
            base: uniform_int_distribution_u8::new(
                uniform_lower_bound_u8_IntervalClosedOpenTag(IntervalClosedOpenTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_u8_IntervalClosedOpenTag(IntervalClosedOpenTag { _empty: 0 }, lo, hi),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, lo: u8, hi: u8) -> Self {
        Self {
            base: uniform_int_distribution_u8::new(
                uniform_lower_bound_u8_IntervalOpenClosedTag(IntervalOpenClosedTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_u8_IntervalOpenClosedTag(IntervalOpenClosedTag { _empty: 0 }, lo, hi),
            ),
        }
    }
}

impl UniformDistributionWrapper_u32 {
    #[inline]
    pub unsafe fn new_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, lo: u32, hi: u32) -> Self {
        Self {
            base: uniform_int_distribution_u32::new(
                uniform_lower_bound_u32_IntervalClosedClosedTag(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_u32_IntervalClosedClosedTag(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, lo: u32, hi: u32) -> Self {
        Self {
            base: uniform_int_distribution_u32::new(
                uniform_lower_bound_u32_IntervalClosedOpenTag(IntervalClosedOpenTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_u32_IntervalClosedOpenTag(IntervalClosedOpenTag { _empty: 0 }, lo, hi),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, lo: u32, hi: u32) -> Self {
        Self {
            base: uniform_int_distribution_u32::new(
                uniform_lower_bound_u32_IntervalOpenClosedTag(IntervalOpenClosedTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_u32_IntervalOpenClosedTag(IntervalOpenClosedTag { _empty: 0 }, lo, hi),
            ),
        }
    }
}

impl UniformDistributionWrapper_usize {
    #[inline]
    pub unsafe fn new_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, lo: usize, hi: usize) -> Self {
        Self {
            base: uniform_int_distribution_usize::new(
                uniform_lower_bound_usize_IntervalClosedClosedTag(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_usize_IntervalClosedClosedTag(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
            ),
        }
    }
}

impl UniformDistributionWrapper_u16 {
    #[inline]
    pub unsafe fn new_IntervalClosedClosedTag(p1: IntervalClosedClosedTag, lo: u16, hi: u16) -> Self {
        Self {
            base: uniform_int_distribution_u16::new(
                uniform_lower_bound_u16_IntervalClosedClosedTag(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_u16_IntervalClosedClosedTag(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_IntervalClosedOpenTag(p1: IntervalClosedOpenTag, lo: u16, hi: u16) -> Self {
        Self {
            base: uniform_int_distribution_u16::new(
                uniform_lower_bound_u16_IntervalClosedOpenTag(IntervalClosedOpenTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_u16_IntervalClosedOpenTag(IntervalClosedOpenTag { _empty: 0 }, lo, hi),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_IntervalOpenClosedTag(p1: IntervalOpenClosedTag, lo: u16, hi: u16) -> Self {
        Self {
            base: uniform_int_distribution_u16::new(
                uniform_lower_bound_u16_IntervalOpenClosedTag(IntervalOpenClosedTag { _empty: 0 }, lo, hi),
                uniform_upper_bound_u16_IntervalOpenClosedTag(IntervalOpenClosedTag { _empty: 0 }, lo, hi),
            ),
        }
    }
}

impl UniformDistributionWrapper_f64 {
    #[inline]
    pub unsafe fn new(lo: f64, hi: f64) -> Self {
        Self {
            base: uniform_real_distribution::new_f64(
                uniform_lower_bound_f64_IntervalClosedOpenTag(rt::zeroed!(IntervalClosedOpenTag), lo, hi),
                uniform_upper_bound_f64_IntervalClosedOpenTag(rt::zeroed!(IntervalClosedOpenTag), lo, hi),
            ),
        }
    }
}

impl UniformDistributionWrapper_i32 {
    #[inline]
    pub unsafe fn new(lo: i32, hi: i32) -> Self {
        Self {
            base: uniform_int_distribution::new(
                uniform_lower_bound_i32_IntervalClosedOpenTag(rt::zeroed!(IntervalClosedOpenTag), lo, hi),
                uniform_upper_bound_i32_IntervalClosedOpenTag(rt::zeroed!(IntervalClosedOpenTag), lo, hi),
            ),
        }
    }
}

impl UniformDistributionWrapper_usize {
    #[inline]
    pub unsafe fn new(lo: usize, hi: usize) -> Self {
        Self {
            base: uniform_int_distribution_usize::new(
                uniform_lower_bound_usize_IntervalClosedOpenTag(rt::zeroed!(IntervalClosedOpenTag), lo, hi),
                uniform_upper_bound_usize_IntervalClosedOpenTag(rt::zeroed!(IntervalClosedOpenTag), lo, hi),
            ),
        }
    }
}

impl UniformDistributionWrapper_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: uniform_int_distribution_u32::new(u32::MIN, u32::MAX) } }
}
