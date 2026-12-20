// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-range.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__algorithm::ranges_max_element::max_element;
use crate::lib::__algorithm::ranges_min_element::min_element;
use crate::lib::__functional::identity::identity;
use crate::lib::__functional::ranges_operations::less;
use crate::lib::__math::abs::abs_i32;
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::bits::SignedMulOverflow64;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{kMaxSafeInteger, kMinSafeInteger};
use crate::src::objects::smi::Smi;

#[inline]
pub unsafe fn IsSafeInteger_isize(value: isize) -> bool {
    value as f64 >= kMinSafeInteger && value as f64 <= kMaxSafeInteger
}

#[inline]
pub unsafe fn IsSafeInteger(value: f64) -> bool {
    if !isfinite_f64(value) {
        return false;
    }
    if value != rt::math::trunc(value) {
        return false;
    }
    let max = kMaxSafeInteger;
    let min = kMinSafeInteger;
    value >= min && value <= max
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range {
    /// These values are either in the safe integer range or they are kInfMin
    /// and/or kInfMax.
    pub min_: isize,
    pub max_: isize,
}

impl Range {
    pub const kInfMin: isize = isize::MIN;

    pub const kInfMax: isize = isize::MAX;

    #[inline]
    pub unsafe fn new_isize(min: isize, max: isize) -> Self {
        let this = Self { min_: min, max_: max };
        if !this.is_empty() {}
        this
    }

    #[inline]
    pub unsafe fn new(value: isize) -> Self { Self::new_isize(value, value) }

    #[inline]
    pub unsafe fn min(this: *const Self) -> __Cr_optional_15d95<isize> {
        if (*this).min_ == Self::kInfMin {
            return __Cr_optional_15d95::<isize>::__Cr_new_9baca();
        }
        __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd((*this).min_)
    }

    #[inline]
    pub unsafe fn max(this: *const Self) -> __Cr_optional_15d95<isize> {
        if (*this).max_ == Self::kInfMax {
            return __Cr_optional_15d95::<isize>::__Cr_new_9baca();
        }
        __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd((*this).max_)
    }

    #[inline]
    pub unsafe fn All() -> Self { Self::new_isize(Self::kInfMin, Self::kInfMax) }

    #[inline]
    pub unsafe fn Empty() -> Self { Self::new_isize(Self::kInfMax, Self::kInfMin) }

    #[inline]
    pub unsafe fn Int32() -> Self { Self::new_isize((-2147483647i32).wrapping_sub(1) as isize, 2147483647) }

    #[inline]
    pub unsafe fn IsInt32(self) -> bool { Self::Int32().contains(self) }

    #[inline]
    pub unsafe fn IsSafeInt(self) -> bool { Self::SafeInt().contains(self) }

    #[inline]
    pub unsafe fn IsSmi(self) -> bool { Self::Smi().contains(self) }

    #[inline]
    pub unsafe fn IsUint32(self) -> bool { Self::Uint32().contains(self) }

    #[inline]
    pub unsafe fn NonNegativeSmi() -> Self { Self::new_isize(0, Smi::kMaxValue as isize) }

    #[inline]
    pub unsafe fn SafeInt() -> Self {
        Self::new_isize(rt::f64_to_isize(kMinSafeInteger), rt::f64_to_isize(kMaxSafeInteger))
    }

    #[inline]
    pub unsafe fn Smi() -> Self { Self::new_isize(Smi::kMinValue as isize, Smi::kMaxValue as isize) }

    #[inline]
    pub unsafe fn Uint32() -> Self { Self::new_isize(0, 4294967295) }

    #[inline]
    pub unsafe fn is_all(self) -> bool { self.min_ == Self::kInfMin && self.max_ == Self::kInfMax }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.max_ < self.min_ }

    #[inline]
    pub unsafe fn is_constant(self) -> bool { self.max_ == self.min_ && self.max_ != Self::kInfMax }

    #[inline]
    pub unsafe fn contains_isize(self, value: isize) -> bool { self.min_ <= value && value <= self.max_ }

    #[inline]
    pub unsafe fn contains(self, other: Self) -> bool {
        if other.is_empty() {
            return false;
        }
        if self.is_empty() {
            return false;
        }
        self.min_ <= other.min_ && other.max_ <= self.max_
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.min_ == other.min_ && self.max_ == other.max_ }

    #[inline]
    pub unsafe fn op_le(self, other: Self) -> bool { self.max_ <= other.min_ }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.max_ < other.min_ }

    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.min_ >= other.max_ }

    #[inline]
    pub unsafe fn op_gt(self, other: Self) -> bool { self.min_ > other.max_ }

    #[inline]
    pub unsafe fn Union(r1: Self, r2: Self) -> Self {
        if r1.is_empty() {
            return r2;
        }
        if r2.is_empty() {
            return r1;
        }
        let min = r1.min_.min(r2.min_);
        let max = r1.max_.max(r2.max_);
        Self::new_isize(min, max)
    }

    #[inline]
    pub unsafe fn Intersect(r1: Self, r2: Self) -> Self {
        if r1.is_empty() || r2.is_empty() {
            return Self::Empty();
        }
        let min = r1.min_.max(r2.min_);
        let max = r1.max_.min(r2.max_);
        if min <= max {
            return Self::new_isize(min, max);
        }
        Self::Empty()
    }

    #[inline]
    pub unsafe fn WidenUpperBound(value: isize) -> isize {
        if value <= Smi::kMaxValue as isize {
            return Smi::kMaxValue as isize;
        }
        if value <= 2147483647 {
            return 2147483647;
        }
        if value <= Self::kInfMax {
            return Self::kInfMax;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn WidenLowerBound(value: isize) -> isize {
        if value >= Smi::kMinValue as isize {
            return Smi::kMinValue as isize;
        }
        if value >= (-2147483647i32).wrapping_sub(1) as isize {
            return (-2147483647i32).wrapping_sub(1) as isize;
        }
        if value >= Self::kInfMin {
            return Self::kInfMin;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Widen(range: Self, new_range: Self) -> Self {
        if range.is_empty() {
            return new_range;
        }
        if new_range.is_empty() {
            return range;
        }
        let mut min = range.min_;
        if new_range.min_ < range.min_ {
            min = Self::WidenLowerBound(new_range.min_);
        }
        let mut max = range.max_;
        if new_range.max_ > range.max_ {
            max = Self::WidenUpperBound(new_range.max_);
        }
        let widened_range = Self::new_isize(min, max);
        // For soundness, widen operation must be an over-approximation.
        widened_range
    }

    #[inline]
    pub unsafe fn Negate(r: Self) -> Self {
        if r.is_empty() {
            return Self::Empty();
        }
        let min: isize = if r.max_ == Self::kInfMax { Self::kInfMin } else { r.max_.wrapping_neg() };
        let max: isize = if r.min_ == Self::kInfMin { Self::kInfMax } else { r.min_.wrapping_neg() };
        Self::new_isize(min, max)
    }

    /// [a, b] + [c, d] = [a+c, b+d]
    #[inline]
    pub unsafe fn Add(r1: Self, r2: Self) -> Self {
        if r1.is_empty() || r2.is_empty() {
            return Self::Empty();
        }
        let mut min = Self::kInfMin;
        if r1.min_ != Self::kInfMin && r2.min_ != Self::kInfMin {
            min = r1.min_.wrapping_add(r2.min_);
            if !IsSafeInteger_isize(min) {
                min = Self::kInfMin;
            }
        }
        let mut max = Self::kInfMax;
        if r1.max_ != Self::kInfMax && r2.max_ != Self::kInfMax {
            max = r1.max_.wrapping_add(r2.max_);
            if !IsSafeInteger_isize(max) {
                max = Self::kInfMax;
            }
        }
        Self::new_isize(min, max)
    }

    /// [a, b] - [c, d] = [a-c, b-d]
    #[inline]
    pub unsafe fn Sub(r1: Self, r2: Self) -> Self { Self::Add(r1, Self::Negate(r2)) }

    /// [a, b] * [c, d] = [min(ac,ad,bc,bd), max(ac,ad,bc,bd)]
    #[inline]
    pub unsafe fn Mul(r1: Self, r2: Self) -> Self {
        if r1.is_empty() || r2.is_empty() {
            return Self::Empty();
        }
        if r1.is_all() || r2.is_all() {
            return Self::All();
        }
        // Multiplication by infinity can produce NaN if the other operand can be 0.
        if ((r1.min_ == Self::kInfMin || r1.max_ == Self::kInfMax) && r2.contains_isize(0))
            || ((r2.min_ == Self::kInfMin || r2.max_ == Self::kInfMax) && r1.contains_isize(0))
        {
            return Self::All();
        }
        let mut results = rt::room!([isize; 4]);
        if SignedMulOverflow64(r1.min_, r2.min_, &raw mut results[0]) {
            return Self::All();
        }
        if SignedMulOverflow64(r1.min_, r2.max_, &raw mut results[1]) {
            return Self::All();
        }
        if SignedMulOverflow64(r1.max_, r2.min_, &raw mut results[2]) {
            return Self::All();
        }
        if SignedMulOverflow64(r1.max_, r2.max_, &raw mut results[3]) {
            return Self::All();
        }
        let mut min = *min_element.call_isize_array_ref_identity_less(
            &raw mut results,
            less { _empty: 0 },
            identity { _empty: 0 },
        );
        let mut max = *max_element.call_isize_array_ref_identity_less(
            &raw mut results,
            less { _empty: 0 },
            identity { _empty: 0 },
        );
        if !IsSafeInteger_isize(min) {
            min = Self::kInfMin;
        }
        if !IsSafeInteger_isize(max) {
            max = Self::kInfMax;
        }
        Self::new_isize(min, max)
    }

    /// [a, b] % [c, d]: the result has the sign of the lhs and a magnitude
    /// strictly smaller than the largest divisor magnitude.
    #[inline]
    pub unsafe fn Mod(r1: Self, r2: Self) -> Self {
        if r1.is_empty() || r2.is_empty() {
            return Self::Empty();
        }
        let mut bound = Self::kInfMax;
        if r2.min_ != Self::kInfMin && r2.max_ != Self::kInfMax {
            let divisor_max = abs_i32(r2.min_).max(abs_i32(r2.max_));
            // A zero divisor deopts, so no value flows out of the node.
            if divisor_max == 0 {
                return Self::Empty();
            }
            bound = divisor_max.wrapping_sub(1);
        }
        let mut min: isize = if r1.min_ == Self::kInfMin { Self::kInfMin } else { r1.min_.min(0) };
        let mut max: isize = if r1.max_ == Self::kInfMax { Self::kInfMax } else { r1.max_.max(0) };
        if bound != Self::kInfMax {
            min = min.max(bound.wrapping_neg());
            max = max.min(bound);
        }
        Self::new_isize(min, max)
    }

    #[inline]
    pub unsafe fn BitwiseAnd(r1: Self, r2: Self) -> Self {
        // TODO(victorgomes): This is copying OperationTyper::NumberBitwiseAnd. Not
        // sure if we need to force both sides to be int32s. I guess a safe int
        // would be enough.
        if !r1.IsInt32() || !r2.IsInt32() {
            return Self::All();
        }
        let lmin = r1.min_;
        let rmin = r2.min_;
        let lmax = r1.max_;
        let rmax = r2.max_;
        let mut min = (-2147483647i32).wrapping_sub(1) as isize;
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
        Self::new_isize(min, max)
    }

    #[inline]
    pub unsafe fn BitwiseOr(r1: Self, r2: Self) -> Self {
        if !r1.IsInt32() || !r2.IsInt32() {
            return Self::All();
        }
        let lmin = r1.min_;
        let rmin = r2.min_;
        let lmax = r1.max_;
        let rmax = r2.max_;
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
        Self::new_isize(min, max)
    }

    #[inline]
    pub unsafe fn BitwiseXor(r1: Self, r2: Self) -> Self {
        // TODO(victorgomes): Improve/refine this case.
        if !r1.IsInt32() || !r2.IsInt32() {
            return Self::All();
        }
        let lmin = r1.min_;
        let rmin = r2.min_;
        let lmax = r1.max_;
        let rmax = r2.max_;
        if (lmin >= 0 && rmin >= 0) || (lmax < 0 && rmax < 0) {
            // Xor-ing negative or non-negative values results in a non-negative
            // value.
            return Self::new_isize(0, 2147483647);
        }
        if (lmax < 0 && rmin >= 0) || (lmin >= 0 && rmax < 0) {
            // Xor-ing a negative and a non-negative value results in a negative
            // value.
            return Self::new_isize((-2147483647i32).wrapping_sub(1) as isize, -1);
        }
        Self::Int32()
    }

    #[inline]
    pub unsafe fn ShiftLeft(r1: Self, r2: Self) -> Self {
        if !r1.IsInt32() || !r2.IsUint32() {
            return Self::All();
        }
        let min_lhs = r1.min_;
        let max_lhs = r1.max_;
        let mut min_rhs = r2.min_;
        let mut max_rhs = r2.max_;
        if max_rhs > 31 {
            // rhs can be larger than the bitmask
            max_rhs = 31;
            min_rhs = 0;
        }
        if max_lhs > i32::MAX.wrapping_shr(max_rhs as u32) as isize
            || min_lhs < (-2147483647i32).wrapping_sub(1).wrapping_shr(max_rhs as u32) as isize
        {
            // overflow possible
            return Self::All();
        }
        let min = ((min_lhs as u32).wrapping_shl(min_rhs as u32) as i32)
            .min((min_lhs as u32).wrapping_shl(max_rhs as u32) as i32) as isize;
        let max = ((max_lhs as u32).wrapping_shl(min_rhs as u32) as i32)
            .max((max_lhs as u32).wrapping_shl(max_rhs as u32) as i32) as isize;
        Self::new_isize(min, max)
    }

    #[inline]
    pub unsafe fn ShiftRight(r1: Self, r2: Self) -> Self {
        if !r1.IsInt32() || !r2.IsUint32() {
            return Self::All();
        }
        let min_lhs = r1.min_;
        let max_lhs = r1.max_;
        let mut min_rhs = r2.min_;
        let mut max_rhs = r2.max_;
        if max_rhs > 31 {
            // rhs can be larger than the bitmask
            max_rhs = 31;
            min_rhs = 0;
        }
        let min = min_lhs.wrapping_shr(min_rhs as u32).min(min_lhs.wrapping_shr(max_rhs as u32));
        let max = max_lhs.wrapping_shr(min_rhs as u32).max(max_lhs.wrapping_shr(max_rhs as u32));
        Self::new_isize(min, max)
    }

    #[inline]
    pub unsafe fn ShiftRightLogical(r1: Self, r2: Self) -> Self {
        if !r1.IsUint32() || !r2.IsUint32() {
            return Self::All();
        }
        let min_lhs = r1.min_;
        let max_lhs = r1.max_;
        let mut min_rhs = r2.min_;
        let mut max_rhs = r2.max_;
        if max_rhs > 31 {
            // rhs can be larger than the bitmask
            max_rhs = 31;
            min_rhs = 0;
        }
        let min = min_lhs.wrapping_shr(max_rhs as u32);
        let max = max_lhs.wrapping_shr(min_rhs as u32);
        Self::new_isize(min, max)
    }

    #[inline]
    pub unsafe fn ConstrainLessThan(mut lhs: Self, rhs: Self) -> Self {
        if lhs.is_empty() || rhs.is_empty() {
            return Self::Empty();
        }
        if rhs.max_ == Self::kInfMax {
            return lhs;
        }
        if rhs.max_ as f64 == kMinSafeInteger {
            // TODO(victorgomes): The range should actually be then be greater than
            // [kInfMin, kMinSafeInteger].
            return Self::Empty();
        }
        if lhs.min_ >= rhs.max_ {
            return lhs;
        }
        lhs.max_ = lhs.max_.min(rhs.max_.wrapping_sub(1));
        lhs
    }

    #[inline]
    pub unsafe fn ConstrainLessThanOrEqual(mut lhs: Self, rhs: Self) -> Self {
        if lhs.is_empty() || rhs.is_empty() {
            return Self::Empty();
        }
        if rhs.is_all() {
            return lhs;
        }
        if lhs.min_ >= rhs.max_ {
            return lhs;
        }
        lhs.max_ = lhs.max_.min(rhs.max_);
        lhs
    }

    #[inline]
    pub unsafe fn ConstrainGreaterThan(mut lhs: Self, rhs: Self) -> Self {
        if lhs.is_empty() || rhs.is_empty() {
            return Self::Empty();
        }
        if rhs.min_ == Self::kInfMin {
            return lhs;
        }
        if rhs.min_ as f64 == kMaxSafeInteger {
            // TODO(victorgomes): The range should actually be then be greater than
            // [kMaxSafeInteger, kInfMax].
            return Self::Empty();
        }
        if lhs.max_ <= rhs.min_ {
            return lhs;
        }
        lhs.min_ = lhs.min_.max(rhs.min_.wrapping_add(1));
        lhs
    }

    #[inline]
    pub unsafe fn ConstrainGreaterThanOrEqual(mut lhs: Self, rhs: Self) -> Self {
        if lhs.is_empty() || rhs.is_empty() {
            return Self::Empty();
        }
        if rhs.is_all() {
            return lhs;
        }
        if lhs.max_ <= rhs.min_ {
            return lhs;
        }
        lhs.min_ = lhs.min_.max(rhs.min_);
        lhs
    }
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, r: *const Range) -> *mut ostream {
    if (*r).is_empty() {
        op_shl_char_traits_i8_i8_ptr(os, c"[]".as_ptr());
        return os;
    }
    op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr());
    if (*r).min_ == Range::kInfMin {
        op_shl_char_traits_i8_i8_ptr(os, c"-∞".as_ptr());
    } else {
        ostream::op_shl_isize(os, (*r).min_);
    }
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    if (*r).max_ == Range::kInfMax {
        op_shl_char_traits_i8_i8_ptr(os, c"+∞".as_ptr());
    } else {
        ostream::op_shl_isize(os, (*r).max_);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
    os
}
