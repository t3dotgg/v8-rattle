// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-range.h

use crate::lib::algorithm::{MAX_ELEMENT, MIN_ELEMENT};
use crate::lib::functional::{RangesLess, identity};
use crate::lib::math::isfinite_f64;
use crate::lib::optional::optional_2;
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::bits::signed_mul_overflow64;
use crate::src::base::logging::unreachable;
use crate::src::common::globals::{MAX_SAFE_INTEGER, MIN_SAFE_INTEGER};
use crate::src::compiler::operator::OpShl;
use crate::src::copies::lib::math::abs;
use crate::src::objects::smi::Smi;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn is_safe_integer(value: isize) -> bool {
    value as f64 >= MIN_SAFE_INTEGER && value as f64 <= MAX_SAFE_INTEGER
}

#[inline]
pub unsafe fn is_safe_integer_f64(value: f64) -> bool {
    if !isfinite_f64(value) {
        return false;
    }
    if value != rt::math::trunc(value) {
        return false;
    }
    let max = MAX_SAFE_INTEGER;
    let min = MIN_SAFE_INTEGER;
    value >= min && value <= max
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range {
    /// These values are either in the safe integer range or they are INF_MIN
    /// and/or INF_MAX.
    pub min: isize,
    pub max: isize,
}

impl Range {
    pub const INF_MIN: isize = isize::MIN;

    pub const INF_MAX: isize = isize::MAX;

    #[inline]
    pub unsafe fn with_max(min: isize, max: isize) -> Self {
        let this = Self { min, max };
        // DCHECK_IMPLIES(min != INF_MIN, IsSafeInteger(min));
        // DCHECK_IMPLIES(max != INF_MAX, IsSafeInteger(max));
        // DCHECK_LE(min, max);
        if !this.is_empty() {}
        this
    }

    #[inline]
    pub unsafe fn new(value: isize) -> Self { Self::with_max(value, value) }

    #[inline]
    pub unsafe fn min(&self) -> optional_2<isize> {
        if self.min == Self::INF_MIN {
            return optional_2::new();
        }
        optional_2::from_value_2(self.min)
    }

    #[inline]
    pub unsafe fn max(&self) -> optional_2<isize> {
        if self.max == Self::INF_MAX {
            return optional_2::new();
        }
        optional_2::from_value_2(self.max)
    }

    #[inline]
    pub unsafe fn all() -> Self { Self::with_max(Self::INF_MIN, Self::INF_MAX) }

    #[inline]
    pub unsafe fn empty() -> Self { Self::with_max(Self::INF_MAX, Self::INF_MIN) }

    #[inline]
    pub unsafe fn int32() -> Self { Self::with_max((-2147483647i32 - 1) as isize, 2147483647) }

    #[inline]
    pub unsafe fn is_int32(self) -> bool { Self::int32().contains_range(self) }

    #[inline]
    pub unsafe fn is_non_negative_int32(self) -> bool { Self::non_negative_int32().contains_range(self) }

    #[inline]
    pub unsafe fn is_safe_int(self) -> bool { Self::safe_int().contains_range(self) }

    #[inline]
    pub unsafe fn is_smi(self) -> bool { Self::smi().contains_range(self) }

    #[inline]
    pub unsafe fn is_uint32(self) -> bool { Self::uint32().contains_range(self) }

    #[inline]
    pub unsafe fn non_negative_int32() -> Self { Self::with_max(0, 2147483647) }

    #[inline]
    pub unsafe fn non_negative_smi() -> Self { Self::with_max(0, Smi::MAX_VALUE as isize) }

    #[inline]
    pub unsafe fn safe_int() -> Self {
        Self::with_max(rt::f64_to_isize(MIN_SAFE_INTEGER), rt::f64_to_isize(MAX_SAFE_INTEGER))
    }

    #[inline]
    pub unsafe fn smi() -> Self { Self::with_max(Smi::MIN_VALUE as isize, Smi::MAX_VALUE as isize) }

    #[inline]
    pub unsafe fn uint32() -> Self { Self::with_max(0, 4294967295) }

    #[inline]
    pub unsafe fn is_all(self) -> bool { self.min == Self::INF_MIN && self.max == Self::INF_MAX }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.max < self.min }

    #[inline]
    pub unsafe fn is_constant(self) -> bool { self.max == self.min && self.max != Self::INF_MAX }

    #[inline]
    pub unsafe fn contains(self, value: isize) -> bool { self.min <= value && value <= self.max }

    #[inline]
    pub unsafe fn contains_range(self, other: Self) -> bool {
        if other.is_empty() {
            return false;
        }
        if self.is_empty() {
            return false;
        }
        self.min <= other.min && other.max <= self.max
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.min == other.min && self.max == other.max }

    #[inline]
    pub unsafe fn le(self, other: Self) -> bool { self.max <= other.min }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.max < other.min }

    #[inline]
    pub unsafe fn ge(self, other: Self) -> bool { self.min >= other.max }

    #[inline]
    pub unsafe fn gt(self, other: Self) -> bool { self.min > other.max }

    #[inline]
    pub unsafe fn union_(r1: Self, r2: Self) -> Self {
        if r1.is_empty() {
            return r2;
        }
        if r2.is_empty() {
            return r1;
        }
        let min = r1.min.min(r2.min);
        let max = r1.max.max(r2.max);
        Self::with_max(min, max)
    }

    #[inline]
    pub unsafe fn intersect(r1: Self, r2: Self) -> Self {
        if r1.is_empty() || r2.is_empty() {
            return Self::empty();
        }
        let min = r1.min.max(r2.min);
        let max = r1.max.min(r2.max);
        if min <= max {
            return Self::with_max(min, max);
        }
        Self::empty()
    }

    #[inline]
    pub unsafe fn widen_upper_bound(value: isize) -> isize {
        if value <= Smi::MAX_VALUE as isize {
            return Smi::MAX_VALUE as isize;
        }
        if value <= 2147483647 {
            return 2147483647;
        }
        if value <= Self::INF_MAX {
            return Self::INF_MAX;
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn widen_lower_bound(value: isize) -> isize {
        if value >= Smi::MIN_VALUE as isize {
            return Smi::MIN_VALUE as isize;
        }
        if value >= (-2147483647i32 - 1) as isize {
            return (-2147483647i32 - 1) as isize;
        }
        if value >= Self::INF_MIN {
            return Self::INF_MIN;
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn widen(range: Self, new_range: Self) -> Self {
        if range.is_empty() {
            return new_range;
        }
        if new_range.is_empty() {
            return range;
        }
        let mut min = range.min;
        if new_range.min < range.min {
            min = Self::widen_lower_bound(new_range.min);
        }
        let mut max = range.max;
        if new_range.max > range.max {
            max = Self::widen_upper_bound(new_range.max);
        }
        let widened_range = Self::with_max(min, max);
        // For soundness, widen operation must be an over-approximation.
        rt::dcheck!(widened_range.contains_range(Self::union_(range, new_range)));
        widened_range
    }

    #[inline]
    pub unsafe fn negate(r: Self) -> Self {
        if r.is_empty() {
            return Self::empty();
        }
        let min: isize = if r.max == Self::INF_MAX { Self::INF_MIN } else { r.max.wrapping_neg() };
        let max: isize = if r.min == Self::INF_MIN { Self::INF_MAX } else { r.min.wrapping_neg() };
        Self::with_max(min, max)
    }

    /// [a, b] + [c, d] = [a+c, b+d]
    #[inline]
    pub unsafe fn add(r1: Self, r2: Self) -> Self {
        if r1.is_empty() || r2.is_empty() {
            return Self::empty();
        }
        let mut min = Self::INF_MIN;
        if r1.min != Self::INF_MIN && r2.min != Self::INF_MIN {
            min = r1.min.wrapping_add(r2.min);
            if !is_safe_integer(min) {
                min = Self::INF_MIN;
            }
        }
        let mut max = Self::INF_MAX;
        if r1.max != Self::INF_MAX && r2.max != Self::INF_MAX {
            max = r1.max.wrapping_add(r2.max);
            if !is_safe_integer(max) {
                max = Self::INF_MAX;
            }
        }
        Self::with_max(min, max)
    }

    /// [a, b] - [c, d] = [a-c, b-d]
    #[inline]
    pub unsafe fn sub(r1: Self, r2: Self) -> Self { Self::add(r1, Self::negate(r2)) }

    /// [a, b] * [c, d] = [min(ac,ad,bc,bd), max(ac,ad,bc,bd)]
    #[inline]
    pub unsafe fn mul(r1: Self, r2: Self) -> Self {
        if r1.is_empty() || r2.is_empty() {
            return Self::empty();
        }
        if r1.is_all() || r2.is_all() {
            return Self::all();
        }
        // Multiplication by infinity can produce NaN if the other operand can be 0.
        if ((r1.min == Self::INF_MIN || r1.max == Self::INF_MAX) && r2.contains(0))
            || ((r2.min == Self::INF_MIN || r2.max == Self::INF_MAX) && r1.contains(0))
        {
            return Self::all();
        }
        let mut results = rt::room!([isize; 4]);
        if signed_mul_overflow64(r1.min, r2.min, results[0].p()) {
            return Self::all();
        }
        if signed_mul_overflow64(r1.min, r2.max, results[1].p()) {
            return Self::all();
        }
        if signed_mul_overflow64(r1.max, r2.min, results[2].p()) {
            return Self::all();
        }
        if signed_mul_overflow64(r1.max, r2.max, results[3].p()) {
            return Self::all();
        }
        let mut min = *MIN_ELEMENT.call(results.p(), RangesLess { _empty: 0 }, identity { _empty: 0 });
        let mut max = *MAX_ELEMENT.call(results.p(), RangesLess { _empty: 0 }, identity { _empty: 0 });
        if !is_safe_integer(min) {
            min = Self::INF_MIN;
        }
        if !is_safe_integer(max) {
            max = Self::INF_MAX;
        }
        Self::with_max(min, max)
    }

    /// [a, b] % [c, d]: the result has the sign of the lhs and a magnitude
    /// strictly smaller than the largest divisor magnitude.
    #[inline]
    pub unsafe fn mod_(r1: Self, r2: Self) -> Self {
        if r1.is_empty() || r2.is_empty() {
            return Self::empty();
        }
        let mut bound = Self::INF_MAX;
        if r2.min != Self::INF_MIN && r2.max != Self::INF_MAX {
            let divisor_max = abs(r2.min).max(abs(r2.max));
            // A zero divisor deopts, so no value flows out of the node.
            if divisor_max == 0 {
                return Self::empty();
            }
            bound = divisor_max.wrapping_sub(1);
        }
        let mut min: isize = if r1.min == Self::INF_MIN { Self::INF_MIN } else { r1.min.min(0) };
        let mut max: isize = if r1.max == Self::INF_MAX { Self::INF_MAX } else { r1.max.max(0) };
        if bound != Self::INF_MAX {
            min = min.max(bound.wrapping_neg());
            max = max.min(bound);
        }
        Self::with_max(min, max)
    }

    #[inline]
    pub unsafe fn bitwise_and(r1: Self, r2: Self) -> Self {
        // TODO(victorgomes): This is copying OperationTyper::number_bitwise_and. Not
        // sure if we need to force both sides to be int32s. I guess a safe int
        // would be enough.
        if !r1.is_int32() || !r2.is_int32() {
            return Self::all();
        }
        let lmin = r1.min;
        let rmin = r2.min;
        let lmax = r1.max;
        let rmax = r2.max;
        let mut min = (-2147483647i32 - 1) as isize;
        // And-ing any two values results in a value no larger than their maximum.
        // Even no larger than their minimum if both values are non-negative.
        let mut max: isize = if lmin >= 0 && rmin >= 0 { lmax.min(rmax) } else { lmax.max(rmax) };
        // And-ing with a non-negative value x causes the result to be between
        // zero and x.
        if lmin >= 0 {
            min = 0;
            max = max.min(lmax);
        }
        if rmin >= 0 {
            min = 0;
            max = max.min(rmax);
        }
        Self::with_max(min, max)
    }

    #[inline]
    pub unsafe fn bitwise_or(r1: Self, r2: Self) -> Self {
        if !r1.is_int32() || !r2.is_int32() {
            return Self::all();
        }
        let lmin = r1.min;
        let rmin = r2.min;
        let lmax = r1.max;
        let rmax = r2.max;
        // Or-ing any two values results in a value no smaller than their minimum.
        // Even no smaller than their maximum if both values are non-negative.
        let mut min: isize = if lmin >= 0 && rmin >= 0 { lmin.max(rmin) } else { lmin.min(rmin) };
        let mut max: isize = 2147483647;
        // Or-ing with 0 is essentially a conversion to int32.
        if rmin == 0 && rmax == 0 {
            min = lmin;
            max = lmax;
        }
        if lmin == 0 && lmax == 0 {
            min = rmin;
            max = rmax;
        }
        if lmax < 0 || rmax < 0 {
            // Or-ing two values of which at least one is negative results in a
            // negative value.
            max = max.min(-1);
        }
        Self::with_max(min, max)
    }

    #[inline]
    pub unsafe fn bitwise_xor(r1: Self, r2: Self) -> Self {
        // TODO(victorgomes): Improve/refine this case.
        if !r1.is_int32() || !r2.is_int32() {
            return Self::all();
        }
        let lmin = r1.min;
        let rmin = r2.min;
        let lmax = r1.max;
        let rmax = r2.max;
        if (lmin >= 0 && rmin >= 0) || (lmax < 0 && rmax < 0) {
            // Xor-ing negative or non-negative values results in a non-negative
            // value.
            return Self::with_max(0, 2147483647);
        }
        if (lmax < 0 && rmin >= 0) || (lmin >= 0 && rmax < 0) {
            // Xor-ing a negative and a non-negative value results in a negative
            // value.
            return Self::with_max((-2147483647i32 - 1) as isize, -1);
        }
        Self::int32()
    }

    #[inline]
    pub unsafe fn shift_left(r1: Self, r2: Self) -> Self {
        if !r1.is_int32() || !r2.is_uint32() {
            return Self::all();
        }
        let min_lhs = r1.min;
        let max_lhs = r1.max;
        let mut min_rhs = r2.min;
        let mut max_rhs = r2.max;
        rt::dcheck!(min_rhs >= 0);
        if max_rhs > 31 {
            // rhs can be larger than the bitmask
            max_rhs = 31;
            min_rhs = 0;
        }
        if max_lhs > i32::MAX.wrapping_shr(max_rhs as u32) as isize
            || min_lhs < (-2147483647i32 - 1).wrapping_shr(max_rhs as u32) as isize
        {
            // overflow possible
            return Self::all();
        }
        let min = ((min_lhs as u32).wrapping_shl(min_rhs as u32) as i32)
            .min((min_lhs as u32).wrapping_shl(max_rhs as u32) as i32) as isize;
        let max = ((max_lhs as u32).wrapping_shl(min_rhs as u32) as i32)
            .max((max_lhs as u32).wrapping_shl(max_rhs as u32) as i32) as isize;
        Self::with_max(min, max)
    }

    #[inline]
    pub unsafe fn shift_right(r1: Self, r2: Self) -> Self {
        if !r1.is_int32() || !r2.is_uint32() {
            return Self::all();
        }
        let min_lhs = r1.min;
        let max_lhs = r1.max;
        let mut min_rhs = r2.min;
        let mut max_rhs = r2.max;
        rt::dcheck!(min_rhs >= 0);
        if max_rhs > 31 {
            // rhs can be larger than the bitmask
            max_rhs = 31;
            min_rhs = 0;
        }
        let min = min_lhs.wrapping_shr(min_rhs as u32).min(min_lhs.wrapping_shr(max_rhs as u32));
        let max = max_lhs.wrapping_shr(min_rhs as u32).max(max_lhs.wrapping_shr(max_rhs as u32));
        Self::with_max(min, max)
    }

    #[inline]
    pub unsafe fn shift_right_logical(r1: Self, r2: Self) -> Self {
        if !r1.is_uint32() || !r2.is_uint32() {
            return Self::all();
        }
        let min_lhs = r1.min;
        let max_lhs = r1.max;
        rt::dcheck!(min_lhs >= 0);
        let mut min_rhs = r2.min;
        let mut max_rhs = r2.max;
        rt::dcheck!(min_rhs >= 0);
        if max_rhs > 31 {
            // rhs can be larger than the bitmask
            max_rhs = 31;
            min_rhs = 0;
        }
        let min = min_lhs.wrapping_shr(max_rhs as u32);
        let max = max_lhs.wrapping_shr(min_rhs as u32);
        rt::dcheck!(0 <= min);
        rt::dcheck!(max <= 4294967295);
        Self::with_max(min, max)
    }

    #[inline]
    pub unsafe fn constrain_less_than(mut lhs: Self, rhs: Self) -> Self {
        if lhs.is_empty() || rhs.is_empty() {
            return Self::empty();
        }
        if rhs.max == Self::INF_MAX {
            return lhs;
        }
        if rhs.max as f64 == MIN_SAFE_INTEGER {
            // TODO(victorgomes): The range should actually be then be greater than
            // [INF_MIN, MIN_SAFE_INTEGER].
            return Self::empty();
        }
        if lhs.min >= rhs.max {
            return lhs;
        }
        lhs.max = lhs.max.min(rhs.max.wrapping_sub(1));
        rt::dcheck!(lhs.min <= lhs.max);
        lhs
    }

    #[inline]
    pub unsafe fn constrain_less_than_or_equal(mut lhs: Self, rhs: Self) -> Self {
        if lhs.is_empty() || rhs.is_empty() {
            return Self::empty();
        }
        if rhs.is_all() {
            return lhs;
        }
        if lhs.min >= rhs.max {
            return lhs;
        }
        lhs.max = lhs.max.min(rhs.max);
        rt::dcheck!(lhs.min <= lhs.max);
        lhs
    }

    #[inline]
    pub unsafe fn constrain_greater_than(mut lhs: Self, rhs: Self) -> Self {
        if lhs.is_empty() || rhs.is_empty() {
            return Self::empty();
        }
        if rhs.min == Self::INF_MIN {
            return lhs;
        }
        if rhs.min as f64 == MAX_SAFE_INTEGER {
            // TODO(victorgomes): The range should actually be then be greater than
            // [kMaxSafeInteger, INF_MAX].
            return Self::empty();
        }
        if lhs.max <= rhs.min {
            return lhs;
        }
        lhs.min = lhs.min.max(rhs.min.wrapping_add(1));
        rt::dcheck!(lhs.min <= lhs.max);
        lhs
    }

    #[inline]
    pub unsafe fn constrain_greater_than_or_equal(mut lhs: Self, rhs: Self) -> Self {
        if lhs.is_empty() || rhs.is_empty() {
            return Self::empty();
        }
        if rhs.is_all() {
            return lhs;
        }
        if lhs.max <= rhs.min {
            return lhs;
        }
        lhs.min = lhs.min.max(rhs.min);
        rt::dcheck!(lhs.min <= lhs.max);
        lhs
    }
}

#[inline]
pub unsafe fn print_range(os: Ptr<ostream>, r: Ptr<Range>) -> Ptr<ostream> {
    if r.is_empty() {
        print_str(os, c"[]".p());
        return os;
    }
    print_str(os, c"[".p());
    if r.min == Range::INF_MIN {
        print_str(os, c"-∞".p());
    } else {
        os.shl_isize(r.min);
    }
    print_str(os, c", ".p());
    if r.max == Range::INF_MAX {
        print_str(os, c"+∞".p());
    } else {
        os.shl_isize(r.max);
    }
    print_str(os, c"]".p());
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<Range>>: op_shl(os: Self, r: Ptr<Range>) -> Self = print_range);
