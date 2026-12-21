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

use std::marker::PhantomData;
use crate::imports::nextafter;
use crate::lib::absl::random::distributions::{IsUniformRangeValid, UniformLowerBound, UniformUpperBound};
use crate::lib::absl::random::uniform_int_distribution::{uniform_int_distribution, uniform_int_distribution_param_type};
use crate::lib::math::isfinite_f64;
use crate::lib::tuple::NewWithIntervalClosedClosedTag;
use rt::{Place as _, Ptr, Text as _};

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

/// The functions
///    uniform_lower_bound(tag, a, b)
/// and
///    uniform_upper_bound(tag, a, b)
/// are used as implementation-details for absl::uniform().
///
/// Conceptually,
///    [a, b] == [uniform_lower_bound(IntervalClosedClosed, a, b),
///               uniform_upper_bound(IntervalClosedClosed, a, b)]
///    (a, b) == [uniform_lower_bound(IntervalOpenOpen, a, b),
///               uniform_upper_bound(IntervalOpenOpen, a, b)]
///    [a, b) == [uniform_lower_bound(IntervalClosedOpen, a, b),
///               uniform_upper_bound(IntervalClosedOpen, a, b)]
///    (a, b] == [uniform_lower_bound(IntervalOpenClosed, a, b),
///               uniform_upper_bound(IntervalOpenClosed, a, b)]
pub unsafe fn uniform_lower_bound_i8(p1: IntervalOpenClosedTag, a: i8, p3: i8) -> i8 {
    (if a < i8::MAX { a as i32 + 1 } else { a as i32 }) as i8
}

pub unsafe fn uniform_lower_bound_i32(p1: IntervalOpenClosedTag, a: i32, p3: i32) -> i32 {
    if a < i32::MAX { a + 1 } else { a }
}

pub unsafe fn uniform_lower_bound_u8(p1: IntervalOpenClosedTag, a: u8, p3: u8) -> u8 {
    (if a < u8::MAX { a as i32 + 1 } else { a as i32 }) as u8
}

pub unsafe fn uniform_lower_bound_u32(p1: IntervalOpenClosedTag, a: u32, p3: u32) -> u32 {
    if a < u32::MAX { a + 1 } else { a }
}

pub unsafe fn uniform_lower_bound_u16(p1: IntervalOpenClosedTag, a: u16, p3: u16) -> u16 {
    (if a < u16::MAX { a as i32 + 1 } else { a as i32 }) as u16
}

rt::forward!(IntervalOpenClosedTag as UniformLowerBound<i8>: uniform_lower_bound(p1: Self, a: i8, p3: i8) -> i8 = uniform_lower_bound_i8);
rt::forward!(IntervalOpenClosedTag as UniformLowerBound<i32>: uniform_lower_bound(p1: Self, a: i32, p3: i32) -> i32 = uniform_lower_bound_i32);
rt::forward!(IntervalOpenClosedTag as UniformLowerBound<u8>: uniform_lower_bound(p1: Self, a: u8, p3: u8) -> u8 = uniform_lower_bound_u8);
rt::forward!(IntervalOpenClosedTag as UniformLowerBound<u32>: uniform_lower_bound(p1: Self, a: u32, p3: u32) -> u32 = uniform_lower_bound_u32);
rt::forward!(IntervalOpenClosedTag as UniformLowerBound<u16>: uniform_lower_bound(p1: Self, a: u16, p3: u16) -> u16 = uniform_lower_bound_u16);

pub unsafe fn uniform_lower_bound_f64(p1: IntervalOpenClosedTag, a: f64, b: f64) -> f64 { nextafter(a, b) }

rt::forward!(IntervalOpenClosedTag as UniformLowerBound<f64>: uniform_lower_bound(p1: Self, a: f64, b: f64) -> f64 = uniform_lower_bound_f64);

pub unsafe fn uniform_lower_bound<NumType: Copy, Tag: Copy>(p1: Tag, a: NumType, p3: NumType) -> NumType { a }

impl<T: Copy> UniformLowerBound<T> for IntervalClosedClosedTag {
    #[inline(always)]
    unsafe fn uniform_lower_bound(p1: Self, a: T, p3: T) -> T {
        uniform_lower_bound::<T, IntervalClosedClosedTag>(p1, a, p3)
    }
}

impl<T: Copy> UniformLowerBound<T> for IntervalClosedOpenTag {
    #[inline(always)]
    unsafe fn uniform_lower_bound(p1: Self, a: T, p3: T) -> T {
        uniform_lower_bound::<T, IntervalClosedOpenTag>(p1, a, p3)
    }
}

pub unsafe fn uniform_upper_bound_i8(p1: IntervalClosedOpenTag, p2: i8, b: i8) -> i8 {
    (if b > i8::MIN { b as i32 - 1 } else { b as i32 }) as i8
}

pub unsafe fn uniform_upper_bound_i32(p1: IntervalClosedOpenTag, p2: i32, b: i32) -> i32 {
    if b > i32::MIN { b - 1 } else { b }
}

pub unsafe fn uniform_upper_bound_u8(p1: IntervalClosedOpenTag, p2: u8, b: u8) -> u8 {
    (if b > u8::MIN { b as i32 - 1 } else { b as i32 }) as u8
}

pub unsafe fn uniform_upper_bound_u32(p1: IntervalClosedOpenTag, p2: u32, b: u32) -> u32 {
    if b > u32::MIN { b - 1 } else { b }
}

pub unsafe fn uniform_upper_bound_usize(p1: IntervalClosedOpenTag, p2: usize, b: usize) -> usize {
    if b > usize::MIN { b - 1 } else { b }
}

pub unsafe fn uniform_upper_bound_u16(p1: IntervalClosedOpenTag, p2: u16, b: u16) -> u16 {
    (if b > u16::MIN { b as i32 - 1 } else { b as i32 }) as u16
}

rt::forward!(IntervalClosedOpenTag as UniformUpperBound<i8>: uniform_upper_bound(p1: Self, p2: i8, b: i8) -> i8 = uniform_upper_bound_i8);
rt::forward!(IntervalClosedOpenTag as UniformUpperBound<i32>: uniform_upper_bound(p1: Self, p2: i32, b: i32) -> i32 = uniform_upper_bound_i32);
rt::forward!(IntervalClosedOpenTag as UniformUpperBound<u8>: uniform_upper_bound(p1: Self, p2: u8, b: u8) -> u8 = uniform_upper_bound_u8);
rt::forward!(IntervalClosedOpenTag as UniformUpperBound<u32>: uniform_upper_bound(p1: Self, p2: u32, b: u32) -> u32 = uniform_upper_bound_u32);
rt::forward!(IntervalClosedOpenTag as UniformUpperBound<usize>: uniform_upper_bound(p1: Self, p2: usize, b: usize) -> usize = uniform_upper_bound_usize);
rt::forward!(IntervalClosedOpenTag as UniformUpperBound<u16>: uniform_upper_bound(p1: Self, p2: u16, b: u16) -> u16 = uniform_upper_bound_u16);

pub unsafe fn uniform_upper_bound_f64(p1: IntervalClosedOpenTag, p2: f64, b: f64) -> f64 { b }

rt::forward!(IntervalClosedOpenTag as UniformUpperBound<f64>: uniform_upper_bound(p1: Self, p2: f64, b: f64) -> f64 = uniform_upper_bound_f64);

pub unsafe fn uniform_upper_bound<IntType: Copy, Tag: Copy>(p1: Tag, p2: IntType, b: IntType) -> IntType { b }

impl<T: Copy> UniformUpperBound<T> for IntervalClosedClosedTag {
    #[inline(always)]
    unsafe fn uniform_upper_bound(p1: Self, p2: T, b: T) -> T {
        uniform_upper_bound::<T, IntervalClosedClosedTag>(p1, p2, b)
    }
}

rt::forward!(IntervalOpenClosedTag as UniformUpperBound<i8>: uniform_upper_bound(p1: Self, p2: i8, b: i8) -> i8 = uniform_upper_bound::<i8, IntervalOpenClosedTag>);
rt::forward!(IntervalOpenClosedTag as UniformUpperBound<i32>: uniform_upper_bound(p1: Self, p2: i32, b: i32) -> i32 = uniform_upper_bound::<i32, IntervalOpenClosedTag>);
rt::forward!(IntervalOpenClosedTag as UniformUpperBound<u8>: uniform_upper_bound(p1: Self, p2: u8, b: u8) -> u8 = uniform_upper_bound::<u8, IntervalOpenClosedTag>);
rt::forward!(IntervalOpenClosedTag as UniformUpperBound<u32>: uniform_upper_bound(p1: Self, p2: u32, b: u32) -> u32 = uniform_upper_bound::<u32, IntervalOpenClosedTag>);
rt::forward!(IntervalOpenClosedTag as UniformUpperBound<u16>: uniform_upper_bound(p1: Self, p2: u16, b: u16) -> u16 = uniform_upper_bound::<u16, IntervalOpenClosedTag>);

pub unsafe fn uniform_upper_bound_interval_open_closed_tag(p1: IntervalOpenClosedTag, p2: f64, b: f64) -> f64 {
    nextafter(b, f64::MAX)
}

rt::forward!(IntervalOpenClosedTag as UniformUpperBound<f64>: uniform_upper_bound(p1: Self, p2: f64, b: f64) -> f64 = uniform_upper_bound_interval_open_closed_tag);

/// Returns whether the bounds are valid for the underlying distribution.
/// Inputs must have already been resolved via uniform*_bound calls.
///
/// The c++ standard constraints in [rand.dist.uni.int] are listed as:
///    requires: lo <= hi.
///
/// In the uniform_int_distrubtion, {lo, hi} are closed, closed. Thus:
/// [0, 0] is legal.
/// [0, 0) is not legal, but [0, 1) is, which translates to [0, 0].
/// (0, 1) is not legal, but (0, 2) is, which translates to [1, 1].
/// (0, 0] is not legal, but (0, 1] is, which translates to [1, 1].
///
/// The c++ standard constraints in [rand.dist.uni.real] are listed as:
///    requires: lo <= hi.
///    requires: (hi - lo) <= numeric_limits<T>::max()
///
/// In the uniform_real_distribution, {lo, hi} are closed, open, Thus:
/// [0, 0] is legal, which is [0, 0+epsilon).
/// [0, 0) is legal.
/// (0, 0) is not legal, but (0-epsilon, 0+epsilon) is.
/// (0, 0] is not legal, but (0, 0+epsilon] is.
pub unsafe fn is_uniform_range_valid(a: f64, b: f64) -> bool { a <= b && isfinite_f64(b - a) }

rt::forward!(f64 as IsUniformRangeValid: is_uniform_range_valid(a: Self, b: Self) -> bool = is_uniform_range_valid);

pub unsafe fn is_uniform_range_valid_value_i8(a: i8, b: i8) -> bool { a <= b }

pub unsafe fn is_uniform_range_valid_value_i32(a: i32, b: i32) -> bool { a <= b }

pub unsafe fn is_uniform_range_valid_value_u8(a: u8, b: u8) -> bool { a <= b }

pub unsafe fn is_uniform_range_valid_value_u32(a: u32, b: u32) -> bool { a <= b }

pub unsafe fn is_uniform_range_valid_value_usize(a: usize, b: usize) -> bool { a <= b }

pub unsafe fn is_uniform_range_valid_value_u16(a: u16, b: u16) -> bool { a <= b }

rt::forward!(i8 as IsUniformRangeValid: is_uniform_range_valid(a: Self, b: Self) -> bool = is_uniform_range_valid_value_i8);
rt::forward!(i32 as IsUniformRangeValid: is_uniform_range_valid(a: Self, b: Self) -> bool = is_uniform_range_valid_value_i32);
rt::forward!(u8 as IsUniformRangeValid: is_uniform_range_valid(a: Self, b: Self) -> bool = is_uniform_range_valid_value_u8);
rt::forward!(u32 as IsUniformRangeValid: is_uniform_range_valid(a: Self, b: Self) -> bool = is_uniform_range_valid_value_u32);
rt::forward!(usize as IsUniformRangeValid: is_uniform_range_valid(a: Self, b: Self) -> bool = is_uniform_range_valid_value_usize);
rt::forward!(u16 as IsUniformRangeValid: is_uniform_range_valid(a: Self, b: Self) -> bool = is_uniform_range_valid_value_u16);

/// UniformDistributionWrapper is used as the underlying distribution type
/// by the absl::uniform template function. It selects the proper Abseil
/// uniform distribution and provides constructor overloads that match the
/// expected parameter order as well as adjusting distribution bounds based
/// on the tag.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformDistributionWrapper<NumType, T = uniform_int_distribution<NumType, NumType>> {
    pub base: T,
    pub _of: PhantomData<NumType>,
}

rt::derives!([NumType: Copy, T: Copy] UniformDistributionWrapper<NumType, T>, base: T);

impl<NumType: Copy, T: Copy> UniformDistributionWrapper<NumType, uniform_int_distribution<NumType, T>> {
    #[inline]
    pub unsafe fn with_(p1: IntervalClosedClosedTag, lo: NumType, hi: NumType) -> Self
    where
        uniform_int_distribution_param_type<NumType, T>:
            crate::lib::absl::random::uniform_int_distribution::New<NumType>,
    {
        Self {
            base: uniform_int_distribution::<NumType, T>::new(
                uniform_lower_bound(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
                uniform_upper_bound(IntervalClosedClosedTag { _empty: 0 }, lo, hi),
            ),
            _of: PhantomData,
        }
    }
}

impl<NumType: Copy, T: Copy> UniformDistributionWrapper<NumType, T> {
    #[inline]
    pub unsafe fn with_interval_closed_open_tag(p1: IntervalClosedOpenTag, lo: NumType, hi: NumType) -> Self
    where
        T: New<NumType>,
        IntervalClosedOpenTag: UniformUpperBound<NumType>,
    {
        Self {
            base: <T as New<NumType>>::new(
                uniform_lower_bound(IntervalClosedOpenTag { _empty: 0 }, lo, hi),
                <IntervalClosedOpenTag as UniformUpperBound<NumType>>::uniform_upper_bound(
                    IntervalClosedOpenTag { _empty: 0 },
                    lo,
                    hi,
                ),
            ),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_interval_open_closed_tag(p1: IntervalOpenClosedTag, lo: NumType, hi: NumType) -> Self
    where
        T: New<NumType>,
        IntervalOpenClosedTag: UniformLowerBound<NumType> + UniformUpperBound<NumType>,
    {
        Self {
            base: <T as New<NumType>>::new(
                <IntervalOpenClosedTag as UniformLowerBound<NumType>>::uniform_lower_bound(
                    IntervalOpenClosedTag { _empty: 0 },
                    lo,
                    hi,
                ),
                <IntervalOpenClosedTag as UniformUpperBound<NumType>>::uniform_upper_bound(
                    IntervalOpenClosedTag { _empty: 0 },
                    lo,
                    hi,
                ),
            ),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_lo(lo: NumType, hi: NumType) -> Self
    where
        T: New<NumType>,
        IntervalClosedOpenTag: UniformUpperBound<NumType>,
    {
        Self {
            base: <T as New<NumType>>::new(
                uniform_lower_bound::<_, IntervalClosedOpenTag>(rt::zeroed!(IntervalClosedOpenTag), lo, hi),
                <IntervalClosedOpenTag as UniformUpperBound<NumType>>::uniform_upper_bound(
                    rt::zeroed!(IntervalClosedOpenTag),
                    lo,
                    hi,
                ),
            ),
            _of: PhantomData,
        }
    }
}

impl UniformDistributionWrapper<u32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: <uniform_int_distribution<u32>>::new(u32::MIN, u32::MAX), _of: PhantomData }
    }
}

pub trait New<IntType>: Sized {
    unsafe fn new(lo: IntType, hi: IntType) -> Self;
}

impl<NumType: Copy, T: Copy> NewWithIntervalClosedClosedTag<IntervalClosedClosedTag, NumType>
    for UniformDistributionWrapper<NumType, uniform_int_distribution<NumType, T>>
where
    uniform_int_distribution_param_type<NumType, T>: crate::lib::absl::random::uniform_int_distribution::New<NumType>,
{
    #[inline(always)]
    unsafe fn new(p1: IntervalClosedClosedTag, lo: NumType, hi: NumType) -> Self {
        UniformDistributionWrapper::<NumType, uniform_int_distribution<NumType, T>>::with_(p1, lo, hi)
    }
}

impl<NumType: Copy, T: Copy> NewWithIntervalClosedClosedTag<IntervalClosedOpenTag, NumType>
    for UniformDistributionWrapper<NumType, T>
where
    T: New<NumType>,
    IntervalClosedOpenTag: UniformUpperBound<NumType>,
{
    #[inline(always)]
    unsafe fn new(p1: IntervalClosedOpenTag, lo: NumType, hi: NumType) -> Self {
        UniformDistributionWrapper::<NumType, T>::with_interval_closed_open_tag(p1, lo, hi)
    }
}

impl<NumType: Copy, T: Copy> NewWithIntervalClosedClosedTag<IntervalOpenClosedTag, NumType>
    for UniformDistributionWrapper<NumType, T>
where
    T: New<NumType>,
    IntervalOpenClosedTag: UniformLowerBound<NumType> + UniformUpperBound<NumType>,
{
    #[inline(always)]
    unsafe fn new(p1: IntervalOpenClosedTag, lo: NumType, hi: NumType) -> Self {
        UniformDistributionWrapper::<NumType, T>::with_interval_open_closed_tag(p1, lo, hi)
    }
}
