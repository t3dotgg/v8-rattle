// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/operation-typer.cc, src/compiler/operation-typer.h

use crate::lib::math::{abs_f64, isnan_f64};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::check;
use crate::src::common::globals::{MAX_INT, MAX_UINT32, MIN_INT};
use crate::src::compiler::common_operator::type_guard_type_of;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationTyper {
    pub zone: *mut Zone,
    pub cache: *const TypeCache,
    pub infinity: Type,
    pub minus_infinity: Type,
    pub singleton_nan_string: Type,
    pub singleton_zero_string: Type,
    pub singleton_false: Type,
    pub singleton_true: Type,
    pub signed32ish: Type,
    pub unsigned32ish: Type,
    pub singleton_empty_string: Type,
    pub truish: Type,
    pub falsish: Type,
}

pub type OperationTyperComparisonOutcomeFlags = u32;
impl OperationTyper {
    pub const COMPARISON_TRUE: OperationTyperComparisonOutcomeFlags = 1;
    pub const COMPARISON_FALSE: OperationTyperComparisonOutcomeFlags = 2;
    pub const COMPARISON_UNDEFINED: OperationTyperComparisonOutcomeFlags = 4;

    #[inline]
    pub unsafe fn singleton_false(this: *const Self) -> Type { (*this).singleton_false }

    #[inline]
    pub unsafe fn singleton_true(this: *const Self) -> Type { (*this).singleton_true }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    pub unsafe fn construct(this: *mut Self, broker: *mut JSHeapBroker, zone: *mut Zone) {
        (*this).zone = zone;
        (*this).cache = TypeCache::get();
        (*this).infinity = Type::new();
        (*this).minus_infinity = Type::new();
        (*this).singleton_nan_string = Type::new();
        (*this).singleton_zero_string = Type::new();
        (*this).singleton_false = Type::new();
        (*this).singleton_true = Type::new();
        (*this).signed32ish = Type::new();
        (*this).unsigned32ish = Type::new();
        (*this).singleton_empty_string = Type::new();
        (*this).truish = Type::new();
        (*this).falsish = Type::new();
        (*this).infinity = Type::constant(f64::INFINITY, zone);
        (*this).minus_infinity = Type::constant(-f64::INFINITY, zone);
        let truncating_to_zero = Type::minus_zero_or_nan();
        rt::dcheck!(!Type::maybe(&raw const truncating_to_zero, Type::integral32()));
        (*this).singleton_empty_string = Type::constant_js_heap_broker_object_ref(
            broker,
            JSHeapBroker::empty_string(broker).base.base.base.base,
            zone,
        );
        (*this).singleton_nan_string = Type::constant_js_heap_broker_object_ref(
            broker,
            JSHeapBroker::nan_string(broker).base.base.base.base,
            zone,
        );
        (*this).singleton_zero_string = Type::constant_js_heap_broker_object_ref(
            broker,
            JSHeapBroker::zero_string(broker).base.base.base.base,
            zone,
        );
        (*this).singleton_false =
            Type::constant_js_heap_broker_object_ref(broker, JSHeapBroker::false_value(broker).base, zone);
        (*this).singleton_true =
            Type::constant_js_heap_broker_object_ref(broker, JSHeapBroker::true_value(broker).base, zone);
        (*this).signed32ish = Type::union_(Type::signed32(), truncating_to_zero, zone);
        (*this).unsigned32ish = Type::union_(Type::unsigned32(), truncating_to_zero, zone);
        (*this).falsish = Type::union_(
            Type::undetectable(),
            Type::union_(
                Type::union_((*this).singleton_false, (*(*this).cache).zeroish, zone),
                (*this).singleton_empty_string,
                zone,
            ),
            zone,
        );
        (*this).truish =
            Type::union_((*this).singleton_true, Type::union_(Type::detectable_receiver(), Type::symbol(), zone), zone);
    }

    /// Typing Phi.
    pub unsafe fn merge(this: *mut Self, left: Type, right: Type) -> Type {
        Type::union_(left, right, Self::zone(this))
    }

    pub unsafe fn weaken_range(this: *mut Self, previous_range: Type, current_range: Type) -> Type {
        const { assert!(rt::len(WEAKEN_MIN_LIMITS.p()) == rt::len(WEAKEN_MAX_LIMITS.p())) };
        let current_min = Type::min(&raw const current_range);
        let mut new_min = current_min;
        // Find the closest lower entry in the list of allowed
        // minima (or negative infinity if there is no such entry).
        if current_min != Type::min(&raw const previous_range) {
            new_min = -f64::INFINITY;
            for min in rt::values_in(WEAKEN_MIN_LIMITS.p()) {
                if min <= current_min {
                    new_min = min;
                    break;
                }
            }
        }
        let current_max = Type::max(&raw const current_range);
        let mut new_max = current_max;
        // Find the closest greater entry in the list of allowed
        // maxima (or infinity if there is no such entry).
        if current_max != Type::max(&raw const previous_range) {
            new_max = f64::INFINITY;
            for max in rt::values_in(WEAKEN_MAX_LIMITS.p()) {
                if max >= current_max {
                    new_max = max;
                    break;
                }
            }
        }
        Type::range_f64(new_min, new_max, Self::zone(this))
    }
}

pub static WEAKEN_MIN_LIMITS: rt::Const<[f64; 24]> = rt::Const::new([
    0.0,
    -1073741824.0,
    -2147483648.0,
    -4294967296.0,
    -8589934592.0,
    -17179869184.0,
    -34359738368.0,
    -68719476736.0,
    -137438953472.0,
    -274877906944.0,
    -549755813888.0,
    -1099511627776.0,
    -2199023255552.0,
    -4398046511104.0,
    -8796093022208.0,
    -17592186044416.0,
    -35184372088832.0,
    -70368744177664.0,
    -140737488355328.0,
    -281474976710656.0,
    -562949953421312.0,
    -1125899906842624.0,
    -1125899906842624.0,
    -4503599627370495.0,
]);

pub static WEAKEN_MAX_LIMITS: rt::Const<[f64; 24]> = rt::Const::new([
    0.0,
    1073741823.0,
    2147483647.0,
    4294967295.0,
    8589934591.0,
    17179869183.0,
    34359738367.0,
    68719476735.0,
    137438953471.0,
    274877906943.0,
    549755813887.0,
    1099511627775.0,
    2199023255551.0,
    4398046511103.0,
    8796093022207.0,
    17592186044415.0,
    35184372088831.0,
    70368744177663.0,
    140737488355327.0,
    281474976710655.0,
    562949953421311.0,
    1125899906842623.0,
    1125899906842623.0,
    4503599627370495.0,
]);

impl OperationTyper {
    pub unsafe fn rangify(this: *mut Self, type_: Type) -> Type {
        if type_.is_range() {
            // Shortcut.
            return type_;
        }
        if !Type::is(&raw const type_, (*(*this).cache).integer) {
            // Give up on non-integer types.
            return type_;
        }
        Type::range_f64(Type::min(&raw const type_), Type::max(&raw const type_), Self::zone(this))
    }
}

/// Returns the array's least element, ignoring NaN.
/// There must be at least one non-NaN element.
/// Any -0 is converted to 0.
pub unsafe fn array_min(a: *mut f64, n: usize) -> f64 {
    rt::dcheck!(0 != n);
    let mut x: f64 = f64::INFINITY;
    for i in 0..n {
        if !isnan_f64(*a.add(i)) {
            x = rt::min(*a.add(i), x);
        }
    }
    rt::dcheck!(!isnan_f64(x));
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

/// Returns the array's greatest element, ignoring NaN.
/// There must be at least one non-NaN element.
/// Any -0 is converted to 0.
pub unsafe fn array_max(a: *mut f64, n: usize) -> f64 {
    rt::dcheck!(0 != n);
    let mut x: f64 = -f64::INFINITY;
    for i in 0..n {
        if !isnan_f64(*a.add(i)) {
            x = rt::max(*a.add(i), x);
        }
    }
    rt::dcheck!(!isnan_f64(x));
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

impl OperationTyper {
    pub unsafe fn add_ranger(this: *mut Self, lhs_min: f64, lhs_max: f64, rhs_min: f64, rhs_max: f64) -> Type {
        let mut results = rt::room!([f64; 4]);
        results[0] = lhs_min + rhs_min;
        results[1] = lhs_min + rhs_max;
        results[2] = lhs_max + rhs_min;
        results[3] = lhs_max + rhs_max;
        // Since none of the inputs can be -0, the result cannot be -0 either.
        // However, it can be nan (the sum of two infinities of opposite sign).
        // On the other hand, if none of the "results" above is nan, then the
        // actual result cannot be nan either.
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*(&raw mut results as *mut f64).offset(i as isize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans == 4 {
            return Type::nan();
        }
        let mut type_ = Type::range_f64(
            array_min(&raw mut results as *mut f64, 4),
            array_max(&raw mut results as *mut f64, 4),
            Self::zone(this),
        );
        if nans > 0 {
            type_ = Type::union_(type_, Type::nan(), Self::zone(this));
        }
        // Examples:
        //   [-inf, -inf] + [+inf, +inf] = NaN
        //   [-inf, -inf] + [n, +inf] = [-inf, -inf] \/ NaN
        //   [-inf, +inf] + [n, +inf] = [-inf, +inf] \/ NaN
        //   [-inf, m] + [n, +inf] = [-inf, +inf] \/ NaN
        type_
    }

    pub unsafe fn subtract_ranger(this: *mut Self, lhs_min: f64, lhs_max: f64, rhs_min: f64, rhs_max: f64) -> Type {
        let mut results = rt::room!([f64; 4]);
        results[0] = lhs_min - rhs_min;
        results[1] = lhs_min - rhs_max;
        results[2] = lhs_max - rhs_min;
        results[3] = lhs_max - rhs_max;
        // Since none of the inputs can be -0, the result cannot be -0.
        // However, it can be nan (the subtraction of two infinities of same sign).
        // On the other hand, if none of the "results" above is nan, then the actual
        // result cannot be nan either.
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*(&raw mut results as *mut f64).offset(i as isize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans == 4 {
            // [inf..inf] - [inf..inf] (all same sign)
            return Type::nan();
        }
        let type_ = Type::range_f64(
            array_min(&raw mut results as *mut f64, 4),
            array_max(&raw mut results as *mut f64, 4),
            Self::zone(this),
        );
        if nans == 0 { type_ } else { Type::union_(type_, Type::nan(), Self::zone(this)) }
    }

    pub unsafe fn multiply_ranger(this: *mut Self, lhs_min: f64, lhs_max: f64, rhs_min: f64, rhs_max: f64) -> Type {
        let mut results = rt::room!([f64; 4]);
        results[0] = lhs_min * rhs_min;
        results[1] = lhs_min * rhs_max;
        results[2] = lhs_max * rhs_min;
        results[3] = lhs_max * rhs_max;
        // If the result may be nan, we give up on calculating a precise type,
        // because the discontinuity makes it too complicated.  Note that even if
        // none of the "results" above is nan, the actual result may still be, so we
        // have to do a different check:
        for i in 0..4i32 {
            if isnan_f64(*(&raw mut results as *mut f64).offset(i as isize)) {
                return (*(*this).cache).integer_or_minus_zero_or_nan;
            }
        }
        let min = array_min(&raw mut results as *mut f64, 4);
        let max = array_max(&raw mut results as *mut f64, 4);
        let mut type_ = Type::range_f64(min, max, Self::zone(this));
        if min <= 0.0 && 0.0 <= max && (lhs_min < 0.0 || rhs_min < 0.0) {
            type_ = Type::union_(type_, Type::minus_zero(), Self::zone(this));
        }
        // 0 * V8_INFINITY is NaN, regardless of sign
        if ((lhs_min == -f64::INFINITY || lhs_max == f64::INFINITY) && (rhs_min <= 0.0 && 0.0 <= rhs_max))
            || ((rhs_min == -f64::INFINITY || rhs_max == f64::INFINITY) && (lhs_min <= 0.0 && 0.0 <= lhs_max))
        {
            type_ = Type::union_(type_, Type::nan(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn convert_receiver(this: *mut Self, mut type_: Type) -> Type {
        if Type::is(&raw const type_, Type::receiver()) {
            return type_;
        }
        let maybe_primitive = Type::maybe(&raw const type_, Type::primitive());
        type_ = Type::intersect(type_, Type::receiver(), Self::zone(this));
        if maybe_primitive {
            // ConvertReceiver maps null and undefined to the JSGlobalProxy of the
            // target function, and all other primitives are wrapped into a
            // JSPrimitiveWrapper.
            type_ = Type::union_(type_, Type::string_wrapper_or_other_object(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn to_number(this: *mut Self, mut type_: Type) -> Type {
        if Type::is(&raw const type_, Type::number()) {
            return type_;
        }
        // If {type} includes any receivers, we cannot tell what kind of
        // Number their callbacks might produce. Similarly in the case
        // where {type} includes String, it's not possible at this point
        // to tell which exact numbers are going to be produced.
        if Type::maybe(&raw const type_, Type::string_or_receiver()) {
            return Type::number();
        }
        // Both Symbol and BigInt primitives will cause exceptions
        // to be thrown from to_number conversions, so they don't
        // contribute to the resulting type anyways.
        type_ = Type::intersect(type_, Type::plain_primitive(), Self::zone(this));
        // This leaves us with Number\/Oddball, so deal with the individual
        // Oddball primitives below.
        rt::dcheck!(Type::is(&raw const type_, Type::number_or_oddball()));
        if Type::maybe(&raw const type_, Type::null()) {
            // to_number(null) => +0
            type_ = Type::union_(type_, (*(*this).cache).singleton_zero, Self::zone(this));
        }
        if Type::maybe(&raw const type_, Type::undefined()) {
            // to_number(undefined) => NaN
            type_ = Type::union_(type_, Type::nan(), Self::zone(this));
        }
        if Type::maybe(&raw const type_, (*this).singleton_false) {
            // to_number(false) => +0
            type_ = Type::union_(type_, (*(*this).cache).singleton_zero, Self::zone(this));
        }
        if Type::maybe(&raw const type_, (*this).singleton_true) {
            // to_number(true) => +1
            type_ = Type::union_(type_, (*(*this).cache).singleton_one, Self::zone(this));
        }
        Type::intersect(type_, Type::number(), Self::zone(this))
    }

    pub unsafe fn to_number_convert_bigint(this: *mut Self, mut type_: Type) -> Type {
        // If the {type} includes any receivers, then the callbacks
        // might actually produce BigInt primitive values here.
        let maybe_bigint =
            Type::maybe(&raw const type_, Type::bigint()) || Type::maybe(&raw const type_, Type::receiver());
        type_ = Self::to_number(this, Type::intersect(type_, Type::non_bigint(), Self::zone(this)));
        // Any BigInt is rounded to an integer Number in the range [-inf, inf].
        if maybe_bigint { Type::union_(type_, (*(*this).cache).integer, Self::zone(this)) } else { type_ }
    }

    pub unsafe fn to_bigint(this: *mut Self, type_: Type) -> Type {
        if Type::is(&raw const type_, Type::bigint()) {
            return type_;
        }
        Type::bigint()
    }

    pub unsafe fn to_bigint_convert_number(this: *mut Self, mut type_: Type) -> Type {
        if Type::is(&raw const type_, Type::unsigned32_or_minus_zero()) {
            return Type::unsigned_bigint63();
        } else if Type::is(&raw const type_, Type::signed32_or_minus_zero()) {
            return Type::signed_bigint64();
        }
        let maybe_number =
            Type::maybe(&raw const type_, Type::number()) || Type::maybe(&raw const type_, Type::receiver());
        type_ = Self::to_bigint(this, Type::intersect(type_, Type::non_number(), Self::zone(this)));
        if maybe_number { Type::union_(type_, Type::bigint(), Self::zone(this)) } else { type_ }
    }

    pub unsafe fn to_numeric(this: *mut Self, mut type_: Type) -> Type {
        // If the {type} includes any receivers, then the callbacks
        // might actually produce BigInt primitive values here.
        if Type::maybe(&raw const type_, Type::receiver()) {
            type_ = Type::union_(type_, Type::bigint(), Self::zone(this));
        }
        Type::union_(
            Self::to_number(this, Type::intersect(type_, Type::non_bigint(), Self::zone(this))),
            Type::intersect(type_, Type::bigint(), Self::zone(this)),
            Self::zone(this),
        )
    }

    pub unsafe fn number_abs(this: *mut Self, mut type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::number()));
        if type_.is_none() {
            return type_;
        }
        let maybe_nan = Type::maybe(&raw const type_, Type::nan());
        let maybe_minuszero = Type::maybe(&raw const type_, Type::minus_zero());
        type_ = Type::intersect(type_, Type::plain_number(), Self::zone(this));
        if !type_.is_none() {
            let max = Type::max(&raw const type_);
            let min = Type::min(&raw const type_);
            if min < 0.0 {
                if Type::is(&raw const type_, (*(*this).cache).integer) {
                    type_ = Type::range_f64(0.0, rt::max(rt::math::fabs(min), rt::math::fabs(max)), Self::zone(this));
                } else {
                    type_ = Type::plain_number();
                }
            }
        }
        if maybe_minuszero {
            type_ = Type::union_(type_, (*(*this).cache).singleton_zero, Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), Self::zone(this));
        }
        type_
    }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_acos(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_acosh(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_asin(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_asinh(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_atan(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_atanh(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_cbrt(this: *mut Self, type_: Type) -> Type { Type::number() }

    pub unsafe fn number_ceil(this: *mut Self, mut type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::number()));
        if Type::is(&raw const type_, (*(*this).cache).integer_or_minus_zero_or_nan) {
            return type_;
        }
        type_ = Type::intersect(type_, Type::nan(), Self::zone(this));
        type_ = Type::union_(type_, (*(*this).cache).integer_or_minus_zero, Self::zone(this));
        type_
    }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_clz32(this: *mut Self, type_: Type) -> Type { (*(*this).cache).zero_to_thirty_two }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_cos(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_cosh(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_exp(this: *mut Self, type_: Type) -> Type {
        Type::union_(Type::plain_number(), Type::nan(), Self::zone(this))
    }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_expm1(this: *mut Self, type_: Type) -> Type { Type::number() }

    pub unsafe fn number_floor(this: *mut Self, mut type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::number()));
        if Type::is(&raw const type_, (*(*this).cache).integer_or_minus_zero_or_nan) {
            return type_;
        }
        type_ = Type::intersect(type_, Type::minus_zero_or_nan(), Self::zone(this));
        type_ = Type::union_(type_, (*(*this).cache).integer, Self::zone(this));
        type_
    }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_fround(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_log(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_log1p(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_log2(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_log10(this: *mut Self, type_: Type) -> Type { Type::number() }

    pub unsafe fn number_round(this: *mut Self, mut type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::number()));
        if Type::is(&raw const type_, (*(*this).cache).integer_or_minus_zero_or_nan) {
            return type_;
        }
        type_ = Type::intersect(type_, Type::nan(), Self::zone(this));
        type_ = Type::union_(type_, (*(*this).cache).integer_or_minus_zero, Self::zone(this));
        type_
    }

    pub unsafe fn number_sign(this: *mut Self, mut type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::number()));
        if Type::is(&raw const type_, (*(*this).cache).zeroish) {
            return type_;
        }
        let maybe_minuszero = Type::maybe(&raw const type_, Type::minus_zero());
        let maybe_nan = Type::maybe(&raw const type_, Type::nan());
        type_ = Type::intersect(type_, Type::plain_number(), Self::zone(this));
        if type_.is_none() {
            // Do nothing.
        } else if Type::max(&raw const type_) < 0.0 {
            type_ = (*(*this).cache).singleton_minus_one;
        } else if Type::max(&raw const type_) <= 0.0 {
            type_ = (*(*this).cache).minus_one_or_zero;
        } else if Type::min(&raw const type_) > 0.0 {
            type_ = (*(*this).cache).singleton_one;
        } else if Type::min(&raw const type_) >= 0.0 {
            type_ = (*(*this).cache).zero_or_one;
        } else {
            type_ = Type::range_f64(-1.0, 1.0, Self::zone(this));
        }
        if maybe_minuszero {
            type_ = Type::union_(type_, Type::minus_zero(), Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), Self::zone(this));
        }
        rt::dcheck!(!type_.is_none());
        type_
    }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_sin(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_sinh(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_sqrt(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_tan(this: *mut Self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_tanh(this: *mut Self, type_: Type) -> Type { Type::number() }

    pub unsafe fn number_trunc(this: *mut Self, mut type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::number()));
        if Type::is(&raw const type_, (*(*this).cache).integer_or_minus_zero_or_nan) {
            return type_;
        }
        type_ = Type::intersect(type_, Type::nan(), Self::zone(this));
        type_ = Type::union_(type_, (*(*this).cache).integer_or_minus_zero, Self::zone(this));
        type_
    }

    pub unsafe fn number_to_boolean(this: *mut Self, type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::number()));
        if type_.is_none() {
            return type_;
        }
        if Type::is(&raw const type_, (*(*this).cache).zeroish) {
            return (*this).singleton_false;
        }
        if Type::is(&raw const type_, Type::plain_number())
            && (Type::max(&raw const type_) < 0.0 || 0.0 < Type::min(&raw const type_))
        {
            // Ruled out nan, -0 and +0.
            return (*this).singleton_true;
        }
        Type::boolean()
    }

    pub unsafe fn number_to_int32(this: *mut Self, type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::number()));
        if Type::is(&raw const type_, Type::signed32()) {
            return type_;
        }
        if Type::is(&raw const type_, (*(*this).cache).zeroish) {
            return (*(*this).cache).singleton_zero;
        }
        if Type::is(&raw const type_, (*this).signed32ish) {
            return Type::intersect(
                Type::union_(type_, (*(*this).cache).singleton_zero, Self::zone(this)),
                Type::signed32(),
                Self::zone(this),
            );
        }
        Type::signed32()
    }

    pub unsafe fn number_to_string(this: *mut Self, type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::number()));
        if type_.is_none() {
            return type_;
        }
        if Type::is(&raw const type_, Type::nan()) {
            return (*this).singleton_nan_string;
        }
        if Type::is(&raw const type_, (*(*this).cache).zero_or_minus_zero) {
            return (*this).singleton_zero_string;
        }
        Type::string()
    }

    pub unsafe fn number_to_uint32(this: *mut Self, type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::number()));
        if Type::is(&raw const type_, Type::unsigned32()) {
            return type_;
        }
        if Type::is(&raw const type_, (*(*this).cache).zeroish) {
            return (*(*this).cache).singleton_zero;
        }
        if Type::is(&raw const type_, (*this).unsigned32ish) {
            return Type::intersect(
                Type::union_(type_, (*(*this).cache).singleton_zero, Self::zone(this)),
                Type::unsigned32(),
                Self::zone(this),
            );
        }
        Type::unsigned32()
    }

    pub unsafe fn number_to_uint8_clamped(this: *mut Self, type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::number()));
        if Type::is(&raw const type_, (*(*this).cache).uint8) {
            return type_;
        }
        (*(*this).cache).uint8
    }

    pub unsafe fn integral32_or_minus_zero_to_bigint(this: *mut Self, type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::number()));
        if Type::is(&raw const type_, Type::unsigned32_or_minus_zero()) {
            return Type::unsigned_bigint63();
        }
        if Type::is(&raw const type_, Type::signed32_or_minus_zero()) {
            return Type::signed_bigint64();
        }
        Type::bigint()
    }

    pub unsafe fn number_silence_nan(this: *mut Self, type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::number_or_undefined()));
        // TODO(jarin): This is a terrible hack; we definitely need a dedicated type
        // for the hole (tagged and/or double). Otherwise if the input is the hole
        // NaN constant, we'd just eliminate this node in JSTypedLowering.

        if Type::maybe(&raw const type_, Type::undefined()) {
            return Type::number_or_undefined();
        }
        if Type::maybe(&raw const type_, Type::nan()) {
            return Type::number();
        }
        type_
    }

    pub unsafe fn speculative_bigint_as_int_n(this: *mut Self, p1: Type) -> Type { Type::signed_bigint64() }

    pub unsafe fn speculative_bigint_as_uint_n(this: *mut Self, p1: Type) -> Type { Type::unsigned_bigint64() }

    pub unsafe fn check_bigint(this: *mut Self, type_: Type) -> Type { Type::bigint() }

    pub unsafe fn checked_bigint_to_bigint64(this: *mut Self, type_: Type) -> Type { Type::signed_bigint64() }

    pub unsafe fn number_add(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        let mut maybe_nan = Type::maybe(&raw const lhs, Type::nan()) || Type::maybe(&raw const rhs, Type::nan());
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero = true;
        if Type::maybe(&raw const lhs, Type::minus_zero()) {
            lhs = Type::union_(lhs, (*(*this).cache).singleton_zero, Self::zone(this));
        } else {
            maybe_minuszero = false;
        }
        if Type::maybe(&raw const rhs, Type::minus_zero()) {
            rhs = Type::union_(rhs, (*(*this).cache).singleton_zero, Self::zone(this));
        } else {
            maybe_minuszero = false;
        }
        // We can give more precise types for integers.
        let mut type_ = Type::none();
        lhs = Type::intersect(lhs, Type::plain_number(), Self::zone(this));
        rhs = Type::intersect(rhs, Type::plain_number(), Self::zone(this));
        if !lhs.is_none() && !rhs.is_none() {
            if Type::is(&raw const lhs, (*(*this).cache).integer) && Type::is(&raw const rhs, (*(*this).cache).integer)
            {
                type_ = Self::add_ranger(
                    this,
                    Type::min(&raw const lhs),
                    Type::max(&raw const lhs),
                    Type::min(&raw const rhs),
                    Type::max(&raw const rhs),
                );
            } else {
                if (Type::maybe(&raw const lhs, (*this).minus_infinity)
                    && Type::maybe(&raw const rhs, (*this).infinity))
                    || (Type::maybe(&raw const rhs, (*this).minus_infinity)
                        && Type::maybe(&raw const lhs, (*this).infinity))
                {
                    maybe_nan = true;
                }
                type_ = Type::plain_number();
            }
        }
        // Take into account the -0 and NaN information computed earlier.
        if maybe_minuszero {
            type_ = Type::union_(type_, Type::minus_zero(), Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn number_subtract(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        let mut maybe_nan = Type::maybe(&raw const lhs, Type::nan()) || Type::maybe(&raw const rhs, Type::nan());
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero = false;
        if Type::maybe(&raw const lhs, Type::minus_zero()) {
            lhs = Type::union_(lhs, (*(*this).cache).singleton_zero, Self::zone(this));
            maybe_minuszero = Type::maybe(&raw const rhs, (*(*this).cache).singleton_zero);
        }
        if Type::maybe(&raw const rhs, Type::minus_zero()) {
            rhs = Type::union_(rhs, (*(*this).cache).singleton_zero, Self::zone(this));
        }
        // We can give more precise types for integers.
        let mut type_ = Type::none();
        lhs = Type::intersect(lhs, Type::plain_number(), Self::zone(this));
        rhs = Type::intersect(rhs, Type::plain_number(), Self::zone(this));
        if !lhs.is_none() && !rhs.is_none() {
            if Type::is(&raw const lhs, (*(*this).cache).integer) && Type::is(&raw const rhs, (*(*this).cache).integer)
            {
                type_ = Self::subtract_ranger(
                    this,
                    Type::min(&raw const lhs),
                    Type::max(&raw const lhs),
                    Type::min(&raw const rhs),
                    Type::max(&raw const rhs),
                );
            } else {
                if (Type::maybe(&raw const lhs, (*this).infinity) && Type::maybe(&raw const rhs, (*this).infinity))
                    || (Type::maybe(&raw const rhs, (*this).minus_infinity)
                        && Type::maybe(&raw const lhs, (*this).minus_infinity))
                {
                    maybe_nan = true;
                }
                type_ = Type::plain_number();
            }
        }
        // Take into account the -0 and NaN information computed earlier.
        if maybe_minuszero {
            type_ = Type::union_(type_, Type::minus_zero(), Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn speculative_additive_safe_integer_add(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        Self::speculative_number_add(this, lhs, rhs)
    }

    pub unsafe fn speculative_additive_safe_integer_subtract(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        Self::speculative_number_subtract(this, lhs, rhs)
    }

    pub unsafe fn speculative_small_integer_add(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        let result = Self::speculative_number_add(this, lhs, rhs);
        // If we have a Smi or Int32 feedback, the representation selection will
        // either truncate or it will check the inputs (i.e., deopt if not int32).
        // In either case the result will be in the safe integer range, so we
        // can bake in the type here. This needs to be in sync with
        // SimplifiedLowering::visit_speculative_additive_op.
        Type::intersect(result, (*(*this).cache).safe_integer_or_minus_zero, Self::zone(this))
    }

    pub unsafe fn speculative_small_integer_subtract(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        let result = Self::speculative_number_subtract(this, lhs, rhs);
        // If we have a Smi or Int32 feedback, the representation selection will
        // either truncate or it will check the inputs (i.e., deopt if not int32).
        // In either case the result will be in the safe integer range, so we
        // can bake in the type here. This needs to be in sync with
        // SimplifiedLowering::visit_speculative_additive_op.
        Type::intersect(result, (*(*this).cache).safe_integer_or_minus_zero, Self::zone(this))
    }

    pub unsafe fn number_multiply(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if Type::is(&raw const lhs, Type::nan()) || Type::is(&raw const rhs, Type::nan()) {
            return Type::nan();
        }
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        let maybe_nan = Type::maybe(&raw const lhs, Type::nan())
            || Type::maybe(&raw const rhs, Type::nan())
            || (Type::maybe(&raw const lhs, (*(*this).cache).zeroish)
                && (Type::min(&raw const rhs) == -f64::INFINITY || Type::max(&raw const rhs) == f64::INFINITY))
            || (Type::maybe(&raw const rhs, (*(*this).cache).zeroish)
                && (Type::min(&raw const lhs) == -f64::INFINITY || Type::max(&raw const lhs) == f64::INFINITY));
        lhs = Type::intersect(lhs, Type::ordered_number(), Self::zone(this));
        rt::dcheck!(!lhs.is_none());
        rhs = Type::intersect(rhs, Type::ordered_number(), Self::zone(this));
        rt::dcheck!(!rhs.is_none());
        // Try to rule out -0.
        let maybe_minuszero = Type::maybe(&raw const lhs, Type::minus_zero())
            || Type::maybe(&raw const rhs, Type::minus_zero())
            || (Type::maybe(&raw const lhs, (*(*this).cache).zeroish) && Type::min(&raw const rhs) < 0.0)
            || (Type::maybe(&raw const rhs, (*(*this).cache).zeroish) && Type::min(&raw const lhs) < 0.0);
        if Type::maybe(&raw const lhs, Type::minus_zero()) {
            lhs = Type::union_(lhs, (*(*this).cache).singleton_zero, Self::zone(this));
            lhs = Type::intersect(lhs, Type::plain_number(), Self::zone(this));
        }
        if Type::maybe(&raw const rhs, Type::minus_zero()) {
            rhs = Type::union_(rhs, (*(*this).cache).singleton_zero, Self::zone(this));
            rhs = Type::intersect(rhs, Type::plain_number(), Self::zone(this));
        }
        // Compute the effective type, utilizing range information if possible.
        let mut type_: Type = if Type::is(&raw const lhs, (*(*this).cache).integer)
            && Type::is(&raw const rhs, (*(*this).cache).integer)
        {
            Self::multiply_ranger(
                this,
                Type::min(&raw const lhs),
                Type::max(&raw const lhs),
                Type::min(&raw const rhs),
                Type::max(&raw const rhs),
            )
        } else {
            Type::ordered_number()
        };
        // Take into account the -0 and NaN information computed earlier.
        if maybe_minuszero {
            type_ = Type::union_(type_, Type::minus_zero(), Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn number_divide(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if Type::is(&raw const lhs, Type::nan()) || Type::is(&raw const rhs, Type::nan()) {
            return Type::nan();
        }
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        let maybe_nan = Type::maybe(&raw const lhs, Type::nan())
            || Type::maybe(&raw const rhs, (*(*this).cache).zeroish)
            || ((Type::min(&raw const lhs) == -f64::INFINITY || Type::max(&raw const lhs) == f64::INFINITY)
                && (Type::min(&raw const rhs) == -f64::INFINITY || Type::max(&raw const rhs) == f64::INFINITY));
        lhs = Type::intersect(lhs, Type::ordered_number(), Self::zone(this));
        rt::dcheck!(!lhs.is_none());
        rhs = Type::intersect(rhs, Type::ordered_number(), Self::zone(this));
        rt::dcheck!(!rhs.is_none());
        // Try to rule out -0.
        let maybe_minuszero = !Type::is(&raw const lhs, (*(*this).cache).integer)
            || (Type::maybe(&raw const lhs, (*(*this).cache).zeroish) && Type::min(&raw const rhs) < 0.0)
            || (Type::min(&raw const rhs) == -f64::INFINITY || Type::max(&raw const rhs) == f64::INFINITY);
        // Take into account the -0 and NaN information computed earlier.
        let mut type_ = Type::plain_number();
        if maybe_minuszero {
            type_ = Type::union_(type_, Type::minus_zero(), Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn number_modulus(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        // Modulus can yield NaN if either {lhs} or {rhs} are NaN, or
        // {lhs} is not finite, or the {rhs} is a zero value.
        let maybe_nan = Type::maybe(&raw const lhs, Type::nan())
            || Type::maybe(&raw const rhs, (*(*this).cache).zeroish)
            || Type::min(&raw const lhs) == -f64::INFINITY
            || Type::max(&raw const lhs) == f64::INFINITY;
        // Deal with -0 inputs, only the signbit of {lhs} matters for the result.
        let mut maybe_minuszero = false;
        if Type::maybe(&raw const lhs, Type::minus_zero()) {
            maybe_minuszero = true;
            lhs = Type::union_(lhs, (*(*this).cache).singleton_zero, Self::zone(this));
        }
        if Type::maybe(&raw const rhs, Type::minus_zero()) {
            rhs = Type::union_(rhs, (*(*this).cache).singleton_zero, Self::zone(this));
        }
        // Rule out NaN and -0, and check what we can do with the remaining type info.
        let mut type_ = Type::none();
        lhs = Type::intersect(lhs, Type::plain_number(), Self::zone(this));
        rhs = Type::intersect(rhs, Type::plain_number(), Self::zone(this));
        // We can only derive a meaningful type if both {lhs} and {rhs} are inhabited,
        // and the {rhs} is not 0, otherwise the result is NaN independent of {lhs}.
        if !lhs.is_none() && !Type::is(&raw const rhs, (*(*this).cache).singleton_zero) {
            // Determine the bounds of {lhs} and {rhs}.
            let lmin = Type::min(&raw const lhs);
            let lmax = Type::max(&raw const lhs);
            let rmin = Type::min(&raw const rhs);
            let rmax = Type::max(&raw const rhs);
            // The sign of the result is the sign of the {lhs}.
            if lmin < 0.0 {
                maybe_minuszero = true;
            }
            // For integer inputs {lhs} and {rhs} we can infer a precise type.
            if Type::is(&raw const lhs, (*(*this).cache).integer) && Type::is(&raw const rhs, (*(*this).cache).integer)
            {
                let labs: f64 = rt::max(abs_f64(lmin), abs_f64(lmax));
                let rabs: f64 = rt::max(abs_f64(rmin), abs_f64(rmax)) - 1.0;
                let abs: f64 = rt::min(labs, rabs);
                let min: f64;
                let max: f64;
                if lmin >= 0.0 {
                    // {lhs} positive.
                    min = 0.0;
                    max = abs;
                } else if lmax <= 0.0 {
                    // {lhs} negative.
                    min = 0.0 - abs;
                    max = 0.0;
                } else {
                    // {lhs} positive or negative.
                    min = 0.0 - abs;
                    max = abs;
                }
                type_ = Type::range_f64(min, max, Self::zone(this));
            } else {
                type_ = Type::plain_number();
            }
        }
        // Take into account the -0 and NaN information computed earlier.
        if maybe_minuszero {
            type_ = Type::union_(type_, Type::minus_zero(), Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn number_bitwise_or(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        lhs = Self::number_to_int32(this, lhs);
        rhs = Self::number_to_int32(this, rhs);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let lmin = Type::min(&raw const lhs);
        let rmin = Type::min(&raw const rhs);
        let lmax = Type::max(&raw const lhs);
        let rmax = Type::max(&raw const rhs);
        // Or-ing any two values results in a value no smaller than their minimum.
        // Even no smaller than their maximum if both values are non-negative.
        let mut min: f64 = if lmin >= 0.0 && rmin >= 0.0 { rt::max(lmin, rmin) } else { rt::min(lmin, rmin) };
        let mut max = MAX_INT as f64;
        // Or-ing with 0 is essentially a conversion to int32.
        if rmin == 0.0 && rmax == 0.0 {
            min = lmin;
            max = lmax;
        }
        if lmin == 0.0 && lmax == 0.0 {
            min = rmin;
            max = rmax;
        }
        if lmax < 0.0 || rmax < 0.0 {
            // Or-ing two values of which at least one is negative results in a negative
            // value.
            max = rt::min(max, -1.0f64);
        }
        Type::range_f64(min, max, Self::zone(this))
    }

    pub unsafe fn number_bitwise_and(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        lhs = Self::number_to_int32(this, lhs);
        rhs = Self::number_to_int32(this, rhs);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let lmin = Type::min(&raw const lhs);
        let rmin = Type::min(&raw const rhs);
        let lmax = Type::max(&raw const lhs);
        let rmax = Type::max(&raw const rhs);
        let mut min = MIN_INT as f64;
        // And-ing any two values results in a value no larger than their maximum.
        // Even no larger than their minimum if both values are non-negative.
        let mut max: f64 = if lmin >= 0.0 && rmin >= 0.0 { rt::min(lmax, rmax) } else { rt::max(lmax, rmax) };
        // And-ing with a non-negative value x causes the result to be between
        // zero and x.
        if lmin >= 0.0 {
            min = 0.0;
            max = rt::min(max, lmax);
        }
        if rmin >= 0.0 {
            min = 0.0;
            max = rt::min(max, rmax);
        }
        Type::range_f64(min, max, Self::zone(this))
    }

    pub unsafe fn number_bitwise_xor(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        lhs = Self::number_to_int32(this, lhs);
        rhs = Self::number_to_int32(this, rhs);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let lmin = Type::min(&raw const lhs);
        let rmin = Type::min(&raw const rhs);
        let lmax = Type::max(&raw const lhs);
        let rmax = Type::max(&raw const rhs);
        if (lmin >= 0.0 && rmin >= 0.0) || (lmax < 0.0 && rmax < 0.0) {
            // Xor-ing negative or non-negative values results in a non-negative value.
            return Type::unsigned31();
        }
        if (lmax < 0.0 && rmin >= 0.0) || (lmin >= 0.0 && rmax < 0.0) {
            // Xor-ing a negative and a non-negative value results in a negative value.
            // TODO(jarin) Use a range here.
            return Type::negative32();
        }
        Type::signed32()
    }

    pub unsafe fn number_shift_left(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        lhs = Self::number_to_int32(this, lhs);
        rhs = Self::number_to_uint32(this, rhs);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let min_lhs: i32 = rt::f64_to_i32(Type::min(&raw const lhs));
        let max_lhs: i32 = rt::f64_to_i32(Type::max(&raw const lhs));
        let mut min_rhs: u32 = rt::f64_to_u32(Type::min(&raw const rhs));
        let mut max_rhs: u32 = rt::f64_to_u32(Type::max(&raw const rhs));
        if max_rhs > 31 {
            // rhs can be larger than the bitmask
            max_rhs = 31;
            min_rhs = 0;
        }
        if max_lhs > MAX_INT.wrapping_shr(max_rhs) || min_lhs < MIN_INT.wrapping_shr(max_rhs) {
            // overflow possible
            return Type::signed32();
        }
        let min =
            ((min_lhs as u32).wrapping_shl(min_rhs) as i32).min((min_lhs as u32).wrapping_shl(max_rhs) as i32) as f64;
        let max =
            ((max_lhs as u32).wrapping_shl(min_rhs) as i32).max((max_lhs as u32).wrapping_shl(max_rhs) as i32) as f64;
        if max == MAX_INT as f64 && min == MIN_INT as f64 {
            return Type::signed32();
        }
        Type::range_f64(min, max, Self::zone(this))
    }

    pub unsafe fn number_shift_right(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        lhs = Self::number_to_int32(this, lhs);
        rhs = Self::number_to_uint32(this, rhs);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let min_lhs: i32 = rt::f64_to_i32(Type::min(&raw const lhs));
        let max_lhs: i32 = rt::f64_to_i32(Type::max(&raw const lhs));
        let mut min_rhs: u32 = rt::f64_to_u32(Type::min(&raw const rhs));
        let mut max_rhs: u32 = rt::f64_to_u32(Type::max(&raw const rhs));
        if max_rhs > 31 {
            // rhs can be larger than the bitmask
            max_rhs = 31;
            min_rhs = 0;
        }
        let min = min_lhs.wrapping_shr(min_rhs).min(min_lhs.wrapping_shr(max_rhs)) as f64;
        let max = max_lhs.wrapping_shr(min_rhs).max(max_lhs.wrapping_shr(max_rhs)) as f64;
        if max == MAX_INT as f64 && min == MIN_INT as f64 {
            return Type::signed32();
        }
        Type::range_f64(min, max, Self::zone(this))
    }

    pub unsafe fn number_shift_right_logical(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        lhs = Self::number_to_uint32(this, lhs);
        rhs = Self::number_to_uint32(this, rhs);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let min_lhs: u32 = rt::f64_to_u32(Type::min(&raw const lhs));
        let max_lhs: u32 = rt::f64_to_u32(Type::max(&raw const lhs));
        let mut min_rhs: u32 = rt::f64_to_u32(Type::min(&raw const rhs));
        let mut max_rhs: u32 = rt::f64_to_u32(Type::max(&raw const rhs));
        if max_rhs > 31 {
            // rhs can be larger than the bitmask
            max_rhs = 31;
            min_rhs = 0;
        }
        let min = min_lhs.wrapping_shr(max_rhs) as f64;
        let max = max_lhs.wrapping_shr(min_rhs) as f64;
        rt::dcheck!(0.0 <= min);
        rt::dcheck!(max <= MAX_UINT32 as f64);
        if min == 0.0 && max == MAX_INT as f64 {
            return Type::unsigned31();
        }
        if min == 0.0 && max == MAX_UINT32 as f64 {
            return Type::unsigned32();
        }
        Type::range_f64(min, max, Self::zone(this))
    }

    // DCHECK(lhs.Is(Type::Number()));
    // DCHECK(rhs.Is(Type::Number()));
    pub unsafe fn number_atan2(this: *mut Self, lhs: Type, rhs: Type) -> Type { Type::number() }

    pub unsafe fn number_imul(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        // TODO(turbofan): We should be able to do better here.
        Type::signed32()
    }

    pub unsafe fn number_max(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if Type::is(&raw const lhs, Type::nan()) || Type::is(&raw const rhs, Type::nan()) {
            return Type::nan();
        }
        let mut type_ = Type::none();
        if Type::maybe(&raw const lhs, Type::nan()) || Type::maybe(&raw const rhs, Type::nan()) {
            type_ = Type::union_(type_, Type::nan(), Self::zone(this));
        }
        if Type::maybe(&raw const lhs, Type::minus_zero()) || Type::maybe(&raw const rhs, Type::minus_zero()) {
            type_ = Type::union_(type_, Type::minus_zero(), Self::zone(this));
            // In order to ensure monotonicity of the computation below, we additionally
            // pretend +0 is present (for simplicity on both sides).
            lhs = Type::union_(lhs, (*(*this).cache).singleton_zero, Self::zone(this));
            rhs = Type::union_(rhs, (*(*this).cache).singleton_zero, Self::zone(this));
        }
        if !Type::is(&raw const lhs, (*(*this).cache).integer_or_minus_zero_or_nan)
            || !Type::is(&raw const rhs, (*(*this).cache).integer_or_minus_zero_or_nan)
        {
            return Type::union_(type_, Type::union_(lhs, rhs, Self::zone(this)), Self::zone(this));
        }
        lhs = Type::intersect(lhs, (*(*this).cache).integer, Self::zone(this));
        rhs = Type::intersect(rhs, (*(*this).cache).integer, Self::zone(this));
        rt::dcheck!(!lhs.is_none());
        rt::dcheck!(!rhs.is_none());
        let min: f64 = rt::max(Type::min(&raw const lhs), Type::min(&raw const rhs));
        let max: f64 = rt::max(Type::max(&raw const lhs), Type::max(&raw const rhs));
        type_ = Type::union_(type_, Type::range_f64(min, max, Self::zone(this)), Self::zone(this));
        type_
    }

    pub unsafe fn number_min(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if Type::is(&raw const lhs, Type::nan()) || Type::is(&raw const rhs, Type::nan()) {
            return Type::nan();
        }
        let mut type_ = Type::none();
        if Type::maybe(&raw const lhs, Type::nan()) || Type::maybe(&raw const rhs, Type::nan()) {
            type_ = Type::union_(type_, Type::nan(), Self::zone(this));
        }
        if Type::maybe(&raw const lhs, Type::minus_zero()) || Type::maybe(&raw const rhs, Type::minus_zero()) {
            type_ = Type::union_(type_, Type::minus_zero(), Self::zone(this));
            // In order to ensure monotonicity of the computation below, we additionally
            // pretend +0 is present (for simplicity on both sides).
            lhs = Type::union_(lhs, (*(*this).cache).singleton_zero, Self::zone(this));
            rhs = Type::union_(rhs, (*(*this).cache).singleton_zero, Self::zone(this));
        }
        if !Type::is(&raw const lhs, (*(*this).cache).integer_or_minus_zero_or_nan)
            || !Type::is(&raw const rhs, (*(*this).cache).integer_or_minus_zero_or_nan)
        {
            return Type::union_(type_, Type::union_(lhs, rhs, Self::zone(this)), Self::zone(this));
        }
        lhs = Type::intersect(lhs, (*(*this).cache).integer, Self::zone(this));
        rhs = Type::intersect(rhs, (*(*this).cache).integer, Self::zone(this));
        rt::dcheck!(!lhs.is_none());
        rt::dcheck!(!rhs.is_none());
        let min: f64 = rt::min(Type::min(&raw const lhs), Type::min(&raw const rhs));
        let max: f64 = rt::min(Type::max(&raw const lhs), Type::max(&raw const rhs));
        type_ = Type::union_(type_, Type::range_f64(min, max, Self::zone(this)), Self::zone(this));
        type_
    }

    pub unsafe fn number_pow(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::number()));
        rt::dcheck!(Type::is(&raw const rhs, Type::number()));
        // TODO(turbofan): We should be able to do better here.
        Type::number()
    }

    pub unsafe fn speculative_number_add(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::speculative_to_number(this, lhs);
        rhs = Self::speculative_to_number(this, rhs);
        Self::number_add(this, lhs, rhs)
    }

    pub unsafe fn speculative_number_subtract(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::speculative_to_number(this, lhs);
        rhs = Self::speculative_to_number(this, rhs);
        Self::number_subtract(this, lhs, rhs)
    }

    pub unsafe fn speculative_number_multiply(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::speculative_to_number(this, lhs);
        rhs = Self::speculative_to_number(this, rhs);
        Self::number_multiply(this, lhs, rhs)
    }

    pub unsafe fn speculative_number_pow(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::speculative_to_number(this, lhs);
        rhs = Self::speculative_to_number(this, rhs);
        Self::number_pow(this, lhs, rhs)
    }

    pub unsafe fn speculative_number_divide(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::speculative_to_number(this, lhs);
        rhs = Self::speculative_to_number(this, rhs);
        Self::number_divide(this, lhs, rhs)
    }

    pub unsafe fn speculative_number_modulus(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::speculative_to_number(this, lhs);
        rhs = Self::speculative_to_number(this, rhs);
        Self::number_modulus(this, lhs, rhs)
    }

    pub unsafe fn speculative_number_bitwise_or(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::speculative_to_number(this, lhs);
        rhs = Self::speculative_to_number(this, rhs);
        Self::number_bitwise_or(this, lhs, rhs)
    }

    pub unsafe fn speculative_number_bitwise_and(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::speculative_to_number(this, lhs);
        rhs = Self::speculative_to_number(this, rhs);
        Self::number_bitwise_and(this, lhs, rhs)
    }

    pub unsafe fn speculative_number_bitwise_xor(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::speculative_to_number(this, lhs);
        rhs = Self::speculative_to_number(this, rhs);
        Self::number_bitwise_xor(this, lhs, rhs)
    }

    pub unsafe fn speculative_number_shift_left(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::speculative_to_number(this, lhs);
        rhs = Self::speculative_to_number(this, rhs);
        Self::number_shift_left(this, lhs, rhs)
    }

    pub unsafe fn speculative_number_shift_right(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::speculative_to_number(this, lhs);
        rhs = Self::speculative_to_number(this, rhs);
        Self::number_shift_right(this, lhs, rhs)
    }

    pub unsafe fn speculative_number_shift_right_logical(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::speculative_to_number(this, lhs);
        rhs = Self::speculative_to_number(this, rhs);
        Self::number_shift_right_logical(this, lhs, rhs)
    }

    pub unsafe fn int32_add(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn int32_less_than_or_equal(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn int32_sub(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn int64_add(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn int64_sub(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn load(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn uint32_div(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn uint32_less_than(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn uint32_less_than_or_equal(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn uint64_div(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn uint64_less_than(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn uint64_less_than_or_equal(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word32_and(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word32_equal(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word32_or(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word32_shl(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word32_shr(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word64_and(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word64_shl(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word64_shr(this: *mut Self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn change_uint32_to_uint64(this: *mut Self, input: Type) -> Type { Type::machine() }

    pub unsafe fn bigint_add(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::bigint()));
        rt::dcheck!(Type::is(&raw const rhs, Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_bitwise_and(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::bigint()));
        rt::dcheck!(Type::is(&raw const rhs, Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_bitwise_or(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::bigint()));
        rt::dcheck!(Type::is(&raw const rhs, Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_bitwise_xor(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::bigint()));
        rt::dcheck!(Type::is(&raw const rhs, Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_divide(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::bigint()));
        rt::dcheck!(Type::is(&raw const rhs, Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_modulus(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::bigint()));
        rt::dcheck!(Type::is(&raw const rhs, Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_multiply(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::bigint()));
        rt::dcheck!(Type::is(&raw const rhs, Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_shift_left(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::bigint()));
        rt::dcheck!(Type::is(&raw const rhs, Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_shift_right(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::bigint()));
        rt::dcheck!(Type::is(&raw const rhs, Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_subtract(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(Type::is(&raw const lhs, Type::bigint()));
        rt::dcheck!(Type::is(&raw const rhs, Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_negate(this: *mut Self, type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::bigint()));
        if type_.is_none() {
            return type_;
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_add(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_bitwise_and(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_bitwise_or(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_bitwise_xor(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_divide(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_modulus(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_multiply(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_shift_left(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_shift_right(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_subtract(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_negate(this: *mut Self, type_: Type) -> Type {
        if type_.is_none() {
            return type_;
        }
        Type::bigint()
    }

    pub unsafe fn speculative_to_bigint(this: *mut Self, type_: Type) -> Type {
        Self::to_bigint(this, Type::intersect(type_, Type::bigint(), Self::zone(this)))
    }

    pub unsafe fn speculative_to_number(this: *mut Self, type_: Type) -> Type {
        Self::to_number(this, Type::intersect(type_, Type::number_or_oddball(), Self::zone(this)))
    }

    pub unsafe fn to_primitive(this: *mut Self, type_: Type) -> Type {
        if Type::is(&raw const type_, Type::primitive()) {
            return type_;
        }
        Type::primitive()
    }

    pub unsafe fn invert(this: *mut Self, type_: Type) -> Type {
        rt::dcheck!(Type::is(&raw const type_, Type::boolean()));
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Self::singleton_false(this)) {
            return Self::singleton_true(this);
        }
        if Type::is(&raw const type_, Self::singleton_true(this)) {
            return Self::singleton_false(this);
        }
        type_
    }

    pub unsafe fn invert_comparison_outcome_flags(
        this: *mut Self,
        outcome: Flags<u32, u32, u32>,
    ) -> Flags<u32, u32, u32> {
        let mut result = Flags::<u32, u32, u32>::with_mask(0);
        if bitand_4(outcome, Self::COMPARISON_UNDEFINED).to_mask_type() != 0 {
            Flags::bitor_assign(&raw mut result, Self::COMPARISON_UNDEFINED);
        }
        if bitand_4(outcome, Self::COMPARISON_TRUE).to_mask_type() != 0 {
            Flags::bitor_assign(&raw mut result, Self::COMPARISON_FALSE);
        }
        if bitand_4(outcome, Self::COMPARISON_FALSE).to_mask_type() != 0 {
            Flags::bitor_assign(&raw mut result, Self::COMPARISON_TRUE);
        }
        result
    }

    pub unsafe fn falsify_undefined(this: *mut Self, outcome: Flags<u32, u32, u32>) -> Type {
        if bitand_4(outcome, Self::COMPARISON_FALSE).to_mask_type() != 0
            || bitand_4(outcome, Self::COMPARISON_UNDEFINED).to_mask_type() != 0
        {
            return if bitand_4(outcome, Self::COMPARISON_TRUE).to_mask_type() != 0 {
                Type::boolean()
            } else {
                Self::singleton_false(this)
            };
        }
        // Type should be non empty, so we know it should be true.
        // DCHECK_NE(0, outcome & COMPARISON_TRUE);
        Self::singleton_true(this)
    }
}

pub unsafe fn js_type(type_: Type) -> Type {
    if Type::is(&raw const type_, Type::boolean()) {
        return Type::boolean();
    }
    if Type::is(&raw const type_, Type::string()) {
        return Type::string();
    }
    if Type::is(&raw const type_, Type::number()) {
        return Type::number();
    }
    if Type::is(&raw const type_, Type::bigint()) {
        return Type::bigint();
    }
    if Type::is(&raw const type_, Type::undefined()) {
        return Type::undefined();
    }
    if Type::is(&raw const type_, Type::null()) {
        return Type::null();
    }
    if Type::is(&raw const type_, Type::symbol()) {
        return Type::symbol();
    }
    if Type::is(&raw const type_, Type::receiver()) {
        // JS "Object"
        return Type::receiver();
    }
    Type::any()
}

impl OperationTyper {
    /// Comparison operators.
    pub unsafe fn same_value(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Type::maybe(&js_type(lhs), js_type(rhs)) {
            return Self::singleton_false(this);
        }
        if Type::is(&raw const lhs, Type::nan()) {
            if Type::is(&raw const rhs, Type::nan()) {
                return Self::singleton_true(this);
            }
            if !Type::maybe(&raw const rhs, Type::nan()) {
                return Self::singleton_false(this);
            }
        } else if Type::is(&raw const rhs, Type::nan()) {
            if !Type::maybe(&raw const lhs, Type::nan()) {
                return Self::singleton_false(this);
            }
        }
        if Type::is(&raw const lhs, Type::minus_zero()) {
            if Type::is(&raw const rhs, Type::minus_zero()) {
                return Self::singleton_true(this);
            }
            if !Type::maybe(&raw const rhs, Type::minus_zero()) {
                return Self::singleton_false(this);
            }
        } else if Type::is(&raw const rhs, Type::minus_zero()) {
            if !Type::maybe(&raw const lhs, Type::minus_zero()) {
                return Self::singleton_false(this);
            }
        }
        if Type::is(&raw const lhs, Type::ordered_number())
            && Type::is(&raw const rhs, Type::ordered_number())
            && (Type::max(&raw const lhs) < Type::min(&raw const rhs)
                || Type::min(&raw const lhs) > Type::max(&raw const rhs))
        {
            return Self::singleton_false(this);
        }
        Type::boolean()
    }

    pub unsafe fn same_value_numbers_only(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        // SameValue and SamevalueNumbersOnly only differ in treatment of
        // strings and biginits. Since the SameValue typer does not do anything
        // special about strings or bigints, we can just use it here.
        Self::same_value(this, lhs, rhs)
    }

    pub unsafe fn strict_equal(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        check!(!lhs.is_none(), c"!lhs.IsNone()");
        check!(!rhs.is_none(), c"!rhs.IsNone()");
        if !Type::maybe(&js_type(lhs), js_type(rhs)) {
            return Self::singleton_false(this);
        }
        if Type::is(&raw const lhs, Type::nan()) || Type::is(&raw const rhs, Type::nan()) {
            return Self::singleton_false(this);
        }
        if Type::is(&raw const lhs, Type::number())
            && Type::is(&raw const rhs, Type::number())
            && (Type::max(&raw const lhs) < Type::min(&raw const rhs)
                || Type::min(&raw const lhs) > Type::max(&raw const rhs))
        {
            return Self::singleton_false(this);
        }
        if Type::is_singleton(&raw const lhs) && Type::is(&raw const rhs, lhs) {
            // Types are equal and are inhabited only by a single semantic value,
            // which is not nan due to the earlier check.
            rt::dcheck!(Type::is(&raw const lhs, rhs));
            return Self::singleton_true(this);
        }
        if (Type::is(&raw const lhs, Type::unique()) || Type::is(&raw const rhs, Type::unique()))
            && !Type::maybe(&raw const lhs, rhs)
        {
            // One of the inputs has a canonical representation but types don't overlap.
            return Self::singleton_false(this);
        }
        Type::boolean()
    }

    /// Check operators.
    pub unsafe fn check_bounds(this: *mut Self, mut index: Type, length: Type) -> Type {
        rt::dcheck!(Type::is(&raw const length, (*(*this).cache).positive_safe_integer));
        if Type::is(&raw const length, (*(*this).cache).singleton_zero) {
            return Type::none();
        }
        let upper_bound = Type::range_f64(0.0, Type::max(&raw const length) - 1.0, Self::zone(this));
        if Type::maybe(&raw const index, Type::string()) {
            return upper_bound;
        }
        if Type::maybe(&raw const index, Type::minus_zero()) {
            index = Type::union_(index, (*(*this).cache).singleton_zero, Self::zone(this));
        }
        Type::intersect(index, upper_bound, Self::zone(this))
    }

    pub unsafe fn check_float64_hole(this: *mut Self, mut type_: Type) -> Type {
        if Type::maybe(&raw const type_, Type::hole()) {
            // Turn a "hole" into undefined.

            type_ = Type::intersect(type_, Type::number_or_undefined(), Self::zone(this));
            type_ = Type::union_(type_, Type::undefined(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn check_number(this: *mut Self, type_: Type) -> Type {
        Type::intersect(type_, Type::number(), Self::zone(this))
    }

    pub unsafe fn check_number_or_undefined(this: *mut Self, type_: Type) -> Type {
        Type::intersect(type_, Type::number_or_undefined(), Self::zone(this))
    }

    pub unsafe fn check_number_fits_int32(this: *mut Self, type_: Type) -> Type {
        Type::intersect(type_, Type::signed32(), Self::zone(this))
    }

    pub unsafe fn type_type_guard(this: *mut Self, sigma_op: *const Operator, input: Type) -> Type {
        Type::intersect(input, type_guard_type_of(sigma_op), Self::zone(this))
    }

    pub unsafe fn convert_tagged_hole_to_undefined(this: *mut Self, input: Type) -> Type {
        if Type::maybe(&raw const input, Type::hole()) {
            // Turn a "hole" into undefined.
            let type_ = Type::intersect(input, Type::non_internal(), Self::zone(this));
            return Type::union_(type_, Type::undefined(), Self::zone(this));
        }
        input
    }

    pub unsafe fn to_boolean(this: *mut Self, type_: Type) -> Type {
        if Type::is(&raw const type_, Type::boolean()) {
            return type_;
        }
        if Type::is(&raw const type_, (*this).falsish) {
            return (*this).singleton_false;
        }
        if Type::is(&raw const type_, (*this).truish) {
            return (*this).singleton_true;
        }
        if Type::is(&raw const type_, Type::number()) {
            return Self::number_to_boolean(this, type_);
        }
        Type::boolean()
    }
}
