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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationTyper {
    pub zone: Ptr<Zone>,
    pub cache: Ptr<TypeCache>,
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
    pub unsafe fn singleton_false(&self) -> Type { self.singleton_false }

    #[inline]
    pub unsafe fn singleton_true(&self) -> Type { self.singleton_true }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    pub unsafe fn construct(&self, broker: Ptr<JSHeapBroker>, zone: Ptr<Zone>) {
        self.m().zone = zone;
        self.m().cache = TypeCache::get();
        self.m().infinity = Type::new();
        self.m().minus_infinity = Type::new();
        self.m().singleton_nan_string = Type::new();
        self.m().singleton_zero_string = Type::new();
        self.m().singleton_false = Type::new();
        self.m().singleton_true = Type::new();
        self.m().signed32ish = Type::new();
        self.m().unsigned32ish = Type::new();
        self.m().singleton_empty_string = Type::new();
        self.m().truish = Type::new();
        self.m().falsish = Type::new();
        self.m().infinity = Type::constant(f64::INFINITY, zone);
        self.m().minus_infinity = Type::constant(-f64::INFINITY, zone);
        let truncating_to_zero = Type::minus_zero_or_nan();
        rt::dcheck!(!truncating_to_zero.maybe(Type::integral32()));
        self.m().singleton_empty_string =
            Type::constant_js_heap_broker_object_ref(broker, broker.empty_string().base.base.base.base, zone);
        self.m().singleton_nan_string =
            Type::constant_js_heap_broker_object_ref(broker, broker.nan_string().base.base.base.base, zone);
        self.m().singleton_zero_string =
            Type::constant_js_heap_broker_object_ref(broker, broker.zero_string().base.base.base.base, zone);
        self.m().singleton_false = Type::constant_js_heap_broker_object_ref(broker, broker.false_value().base, zone);
        self.m().singleton_true = Type::constant_js_heap_broker_object_ref(broker, broker.true_value().base, zone);
        self.m().signed32ish = Type::union_(Type::signed32(), truncating_to_zero, zone);
        self.m().unsigned32ish = Type::union_(Type::unsigned32(), truncating_to_zero, zone);
        self.m().falsish = Type::union_(
            Type::undetectable(),
            Type::union_(
                Type::union_(self.singleton_false, self.cache.zeroish, zone),
                self.singleton_empty_string,
                zone,
            ),
            zone,
        );
        self.m().truish =
            Type::union_(self.singleton_true, Type::union_(Type::detectable_receiver(), Type::symbol(), zone), zone);
    }

    /// Typing Phi.
    pub unsafe fn merge(&self, left: Type, right: Type) -> Type { Type::union_(left, right, self.zone()) }

    pub unsafe fn weaken_range(&self, previous_range: Type, current_range: Type) -> Type {
        const { assert!(rt::len(WEAKEN_MIN_LIMITS.p()) == rt::len(WEAKEN_MAX_LIMITS.p())) };
        let current_min = current_range.min();
        let mut new_min = current_min;
        // Find the closest lower entry in the list of allowed
        // minima (or negative infinity if there is no such entry).
        if current_min != previous_range.min() {
            new_min = -f64::INFINITY;
            for min in rt::values_in(WEAKEN_MIN_LIMITS.p()) {
                if min <= current_min {
                    new_min = min;
                    break;
                }
            }
        }
        let current_max = current_range.max();
        let mut new_max = current_max;
        // Find the closest greater entry in the list of allowed
        // maxima (or infinity if there is no such entry).
        if current_max != previous_range.max() {
            new_max = f64::INFINITY;
            for max in rt::values_in(WEAKEN_MAX_LIMITS.p()) {
                if max >= current_max {
                    new_max = max;
                    break;
                }
            }
        }
        Type::range_f64(new_min, new_max, self.zone())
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
    pub unsafe fn rangify(&self, type_: Type) -> Type {
        if type_.is_range() {
            // Shortcut.
            return type_;
        }
        if !type_.is(self.cache.integer) {
            // Give up on non-integer types.
            return type_;
        }
        Type::range_f64(type_.min(), type_.max(), self.zone())
    }
}

/// Returns the array's least element, ignoring NaN.
/// There must be at least one non-NaN element.
/// Any -0 is converted to 0.
pub unsafe fn array_min(a: Ptr<f64>, n: usize) -> f64 {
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
pub unsafe fn array_max(a: Ptr<f64>, n: usize) -> f64 {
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
    pub unsafe fn add_ranger(&self, lhs_min: f64, lhs_max: f64, rhs_min: f64, rhs_max: f64) -> Type {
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
            if isnan_f64(*results.p().cast::<f64>().offset(i as isize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans == 4 {
            return Type::nan();
        }
        let mut type_ =
            Type::range_f64(array_min(results.p().cast(), 4), array_max(results.p().cast(), 4), self.zone());
        if nans > 0 {
            type_ = Type::union_(type_, Type::nan(), self.zone());
        }
        // Examples:
        //   [-inf, -inf] + [+inf, +inf] = NaN
        //   [-inf, -inf] + [n, +inf] = [-inf, -inf] \/ NaN
        //   [-inf, +inf] + [n, +inf] = [-inf, +inf] \/ NaN
        //   [-inf, m] + [n, +inf] = [-inf, +inf] \/ NaN
        type_
    }

    pub unsafe fn subtract_ranger(&self, lhs_min: f64, lhs_max: f64, rhs_min: f64, rhs_max: f64) -> Type {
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
            if isnan_f64(*results.p().cast::<f64>().offset(i as isize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans == 4 {
            // [inf..inf] - [inf..inf] (all same sign)
            return Type::nan();
        }
        let type_ = Type::range_f64(array_min(results.p().cast(), 4), array_max(results.p().cast(), 4), self.zone());
        if nans == 0 { type_ } else { Type::union_(type_, Type::nan(), self.zone()) }
    }

    pub unsafe fn multiply_ranger(&self, lhs_min: f64, lhs_max: f64, rhs_min: f64, rhs_max: f64) -> Type {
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
            if isnan_f64(*results.p().cast::<f64>().offset(i as isize)) {
                return self.cache.integer_or_minus_zero_or_nan;
            }
        }
        let min = array_min(results.p().cast(), 4);
        let max = array_max(results.p().cast(), 4);
        let mut type_ = Type::range_f64(min, max, self.zone());
        if min <= 0.0 && 0.0 <= max && (lhs_min < 0.0 || rhs_min < 0.0) {
            type_ = Type::union_(type_, Type::minus_zero(), self.zone());
        }
        // 0 * V8_INFINITY is NaN, regardless of sign
        if ((lhs_min == -f64::INFINITY || lhs_max == f64::INFINITY) && (rhs_min <= 0.0 && 0.0 <= rhs_max))
            || ((rhs_min == -f64::INFINITY || rhs_max == f64::INFINITY) && (lhs_min <= 0.0 && 0.0 <= lhs_max))
        {
            type_ = Type::union_(type_, Type::nan(), self.zone());
        }
        type_
    }

    pub unsafe fn convert_receiver(&self, mut type_: Type) -> Type {
        if type_.is(Type::receiver()) {
            return type_;
        }
        let maybe_primitive = type_.maybe(Type::primitive());
        type_ = Type::intersect(type_, Type::receiver(), self.zone());
        if maybe_primitive {
            // ConvertReceiver maps null and undefined to the JSGlobalProxy of the
            // target function, and all other primitives are wrapped into a
            // JSPrimitiveWrapper.
            type_ = Type::union_(type_, Type::string_wrapper_or_other_object(), self.zone());
        }
        type_
    }

    pub unsafe fn to_number(&self, mut type_: Type) -> Type {
        if type_.is(Type::number()) {
            return type_;
        }
        // If {type} includes any receivers, we cannot tell what kind of
        // Number their callbacks might produce. Similarly in the case
        // where {type} includes String, it's not possible at this point
        // to tell which exact numbers are going to be produced.
        if type_.maybe(Type::string_or_receiver()) {
            return Type::number();
        }
        // Both Symbol and BigInt primitives will cause exceptions
        // to be thrown from to_number conversions, so they don't
        // contribute to the resulting type anyways.
        type_ = Type::intersect(type_, Type::plain_primitive(), self.zone());
        // This leaves us with Number\/Oddball, so deal with the individual
        // Oddball primitives below.
        rt::dcheck!(type_.is(Type::number_or_oddball()));
        if type_.maybe(Type::null()) {
            // to_number(null) => +0
            type_ = Type::union_(type_, self.cache.singleton_zero, self.zone());
        }
        if type_.maybe(Type::undefined()) {
            // to_number(undefined) => NaN
            type_ = Type::union_(type_, Type::nan(), self.zone());
        }
        if type_.maybe(self.singleton_false) {
            // to_number(false) => +0
            type_ = Type::union_(type_, self.cache.singleton_zero, self.zone());
        }
        if type_.maybe(self.singleton_true) {
            // to_number(true) => +1
            type_ = Type::union_(type_, self.cache.singleton_one, self.zone());
        }
        Type::intersect(type_, Type::number(), self.zone())
    }

    pub unsafe fn to_number_convert_bigint(&self, mut type_: Type) -> Type {
        // If the {type} includes any receivers, then the callbacks
        // might actually produce BigInt primitive values here.
        let maybe_bigint = type_.maybe(Type::bigint()) || type_.maybe(Type::receiver());
        type_ = self.to_number(Type::intersect(type_, Type::non_bigint(), self.zone()));
        // Any BigInt is rounded to an integer Number in the range [-inf, inf].
        if maybe_bigint { Type::union_(type_, self.cache.integer, self.zone()) } else { type_ }
    }

    pub unsafe fn to_bigint(&self, type_: Type) -> Type {
        if type_.is(Type::bigint()) {
            return type_;
        }
        Type::bigint()
    }

    pub unsafe fn to_bigint_convert_number(&self, mut type_: Type) -> Type {
        if type_.is(Type::unsigned32_or_minus_zero()) {
            return Type::unsigned_bigint63();
        } else if type_.is(Type::signed32_or_minus_zero()) {
            return Type::signed_bigint64();
        }
        let maybe_number = type_.maybe(Type::number()) || type_.maybe(Type::receiver());
        type_ = self.to_bigint(Type::intersect(type_, Type::non_number(), self.zone()));
        if maybe_number { Type::union_(type_, Type::bigint(), self.zone()) } else { type_ }
    }

    pub unsafe fn to_numeric(&self, mut type_: Type) -> Type {
        // If the {type} includes any receivers, then the callbacks
        // might actually produce BigInt primitive values here.
        if type_.maybe(Type::receiver()) {
            type_ = Type::union_(type_, Type::bigint(), self.zone());
        }
        Type::union_(
            self.to_number(Type::intersect(type_, Type::non_bigint(), self.zone())),
            Type::intersect(type_, Type::bigint(), self.zone()),
            self.zone(),
        )
    }

    pub unsafe fn number_abs(&self, mut type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::number()));
        if type_.is_none() {
            return type_;
        }
        let maybe_nan = type_.maybe(Type::nan());
        let maybe_minuszero = type_.maybe(Type::minus_zero());
        type_ = Type::intersect(type_, Type::plain_number(), self.zone());
        if !type_.is_none() {
            let max = type_.max();
            let min = type_.min();
            if min < 0.0 {
                if type_.is(self.cache.integer) {
                    type_ = Type::range_f64(0.0, rt::max(rt::math::fabs(min), rt::math::fabs(max)), self.zone());
                } else {
                    type_ = Type::plain_number();
                }
            }
        }
        if maybe_minuszero {
            type_ = Type::union_(type_, self.cache.singleton_zero, self.zone());
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), self.zone());
        }
        type_
    }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_acos(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_acosh(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_asin(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_asinh(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_atan(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_atanh(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_cbrt(&self, type_: Type) -> Type { Type::number() }

    pub unsafe fn number_ceil(&self, mut type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::number()));
        if type_.is(self.cache.integer_or_minus_zero_or_nan) {
            return type_;
        }
        type_ = Type::intersect(type_, Type::nan(), self.zone());
        type_ = Type::union_(type_, self.cache.integer_or_minus_zero, self.zone());
        type_
    }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_clz32(&self, type_: Type) -> Type { self.cache.zero_to_thirty_two }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_cos(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_cosh(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_exp(&self, type_: Type) -> Type {
        Type::union_(Type::plain_number(), Type::nan(), self.zone())
    }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_expm1(&self, type_: Type) -> Type { Type::number() }

    pub unsafe fn number_floor(&self, mut type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::number()));
        if type_.is(self.cache.integer_or_minus_zero_or_nan) {
            return type_;
        }
        type_ = Type::intersect(type_, Type::minus_zero_or_nan(), self.zone());
        type_ = Type::union_(type_, self.cache.integer, self.zone());
        type_
    }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_fround(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_log(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_log1p(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_log2(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_log10(&self, type_: Type) -> Type { Type::number() }

    pub unsafe fn number_round(&self, mut type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::number()));
        if type_.is(self.cache.integer_or_minus_zero_or_nan) {
            return type_;
        }
        type_ = Type::intersect(type_, Type::nan(), self.zone());
        type_ = Type::union_(type_, self.cache.integer_or_minus_zero, self.zone());
        type_
    }

    pub unsafe fn number_sign(&self, mut type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::number()));
        if type_.is(self.cache.zeroish) {
            return type_;
        }
        let maybe_minuszero = type_.maybe(Type::minus_zero());
        let maybe_nan = type_.maybe(Type::nan());
        type_ = Type::intersect(type_, Type::plain_number(), self.zone());
        if type_.is_none() {
            // Do nothing.
        } else if type_.max() < 0.0 {
            type_ = self.cache.singleton_minus_one;
        } else if type_.max() <= 0.0 {
            type_ = self.cache.minus_one_or_zero;
        } else if type_.min() > 0.0 {
            type_ = self.cache.singleton_one;
        } else if type_.min() >= 0.0 {
            type_ = self.cache.zero_or_one;
        } else {
            type_ = Type::range_f64(-1.0, 1.0, self.zone());
        }
        if maybe_minuszero {
            type_ = Type::union_(type_, Type::minus_zero(), self.zone());
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), self.zone());
        }
        rt::dcheck!(!type_.is_none());
        type_
    }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_sin(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_sinh(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_sqrt(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_tan(&self, type_: Type) -> Type { Type::number() }

    // DCHECK(type.Is(Type::Number()));
    pub unsafe fn number_tanh(&self, type_: Type) -> Type { Type::number() }

    pub unsafe fn number_trunc(&self, mut type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::number()));
        if type_.is(self.cache.integer_or_minus_zero_or_nan) {
            return type_;
        }
        type_ = Type::intersect(type_, Type::nan(), self.zone());
        type_ = Type::union_(type_, self.cache.integer_or_minus_zero, self.zone());
        type_
    }

    pub unsafe fn number_to_boolean(&self, type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::number()));
        if type_.is_none() {
            return type_;
        }
        if type_.is(self.cache.zeroish) {
            return self.singleton_false;
        }
        if type_.is(Type::plain_number()) && (type_.max() < 0.0 || 0.0 < type_.min()) {
            // Ruled out nan, -0 and +0.
            return self.singleton_true;
        }
        Type::boolean()
    }

    pub unsafe fn number_to_int32(&self, type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::number()));
        if type_.is(Type::signed32()) {
            return type_;
        }
        if type_.is(self.cache.zeroish) {
            return self.cache.singleton_zero;
        }
        if type_.is(self.signed32ish) {
            return Type::intersect(
                Type::union_(type_, self.cache.singleton_zero, self.zone()),
                Type::signed32(),
                self.zone(),
            );
        }
        Type::signed32()
    }

    pub unsafe fn number_to_string(&self, type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::number()));
        if type_.is_none() {
            return type_;
        }
        if type_.is(Type::nan()) {
            return self.singleton_nan_string;
        }
        if type_.is(self.cache.zero_or_minus_zero) {
            return self.singleton_zero_string;
        }
        Type::string()
    }

    pub unsafe fn number_to_uint32(&self, type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::number()));
        if type_.is(Type::unsigned32()) {
            return type_;
        }
        if type_.is(self.cache.zeroish) {
            return self.cache.singleton_zero;
        }
        if type_.is(self.unsigned32ish) {
            return Type::intersect(
                Type::union_(type_, self.cache.singleton_zero, self.zone()),
                Type::unsigned32(),
                self.zone(),
            );
        }
        Type::unsigned32()
    }

    pub unsafe fn number_to_uint8_clamped(&self, type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::number()));
        if type_.is(self.cache.uint8) {
            return type_;
        }
        self.cache.uint8
    }

    pub unsafe fn integral32_or_minus_zero_to_bigint(&self, type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::number()));
        if type_.is(Type::unsigned32_or_minus_zero()) {
            return Type::unsigned_bigint63();
        }
        if type_.is(Type::signed32_or_minus_zero()) {
            return Type::signed_bigint64();
        }
        Type::bigint()
    }

    pub unsafe fn number_silence_nan(&self, type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::number_or_undefined()));
        // TODO(jarin): This is a terrible hack; we definitely need a dedicated type
        // for the hole (tagged and/or double). Otherwise if the input is the hole
        // NaN constant, we'd just eliminate this node in JSTypedLowering.

        if type_.maybe(Type::undefined()) {
            return Type::number_or_undefined();
        }
        if type_.maybe(Type::nan()) {
            return Type::number();
        }
        type_
    }

    pub unsafe fn speculative_bigint_as_int_n(&self, p1: Type) -> Type { Type::signed_bigint64() }

    pub unsafe fn speculative_bigint_as_uint_n(&self, p1: Type) -> Type { Type::unsigned_bigint64() }

    pub unsafe fn check_bigint(&self, type_: Type) -> Type { Type::bigint() }

    pub unsafe fn checked_bigint_to_bigint64(&self, type_: Type) -> Type { Type::signed_bigint64() }

    pub unsafe fn number_add(&self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        let mut maybe_nan = lhs.maybe(Type::nan()) || rhs.maybe(Type::nan());
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero = true;
        if lhs.maybe(Type::minus_zero()) {
            lhs = Type::union_(lhs, self.cache.singleton_zero, self.zone());
        } else {
            maybe_minuszero = false;
        }
        if rhs.maybe(Type::minus_zero()) {
            rhs = Type::union_(rhs, self.cache.singleton_zero, self.zone());
        } else {
            maybe_minuszero = false;
        }
        // We can give more precise types for integers.
        let mut type_ = Type::none();
        lhs = Type::intersect(lhs, Type::plain_number(), self.zone());
        rhs = Type::intersect(rhs, Type::plain_number(), self.zone());
        if !lhs.is_none() && !rhs.is_none() {
            if lhs.is(self.cache.integer) && rhs.is(self.cache.integer) {
                type_ = self.add_ranger(lhs.min(), lhs.max(), rhs.min(), rhs.max());
            } else {
                if (lhs.maybe(self.minus_infinity) && rhs.maybe(self.infinity))
                    || (rhs.maybe(self.minus_infinity) && lhs.maybe(self.infinity))
                {
                    maybe_nan = true;
                }
                type_ = Type::plain_number();
            }
        }
        // Take into account the -0 and NaN information computed earlier.
        if maybe_minuszero {
            type_ = Type::union_(type_, Type::minus_zero(), self.zone());
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), self.zone());
        }
        type_
    }

    pub unsafe fn number_subtract(&self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        let mut maybe_nan = lhs.maybe(Type::nan()) || rhs.maybe(Type::nan());
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero = false;
        if lhs.maybe(Type::minus_zero()) {
            lhs = Type::union_(lhs, self.cache.singleton_zero, self.zone());
            maybe_minuszero = rhs.maybe(self.cache.singleton_zero);
        }
        if rhs.maybe(Type::minus_zero()) {
            rhs = Type::union_(rhs, self.cache.singleton_zero, self.zone());
        }
        // We can give more precise types for integers.
        let mut type_ = Type::none();
        lhs = Type::intersect(lhs, Type::plain_number(), self.zone());
        rhs = Type::intersect(rhs, Type::plain_number(), self.zone());
        if !lhs.is_none() && !rhs.is_none() {
            if lhs.is(self.cache.integer) && rhs.is(self.cache.integer) {
                type_ = self.subtract_ranger(lhs.min(), lhs.max(), rhs.min(), rhs.max());
            } else {
                if (lhs.maybe(self.infinity) && rhs.maybe(self.infinity))
                    || (rhs.maybe(self.minus_infinity) && lhs.maybe(self.minus_infinity))
                {
                    maybe_nan = true;
                }
                type_ = Type::plain_number();
            }
        }
        // Take into account the -0 and NaN information computed earlier.
        if maybe_minuszero {
            type_ = Type::union_(type_, Type::minus_zero(), self.zone());
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), self.zone());
        }
        type_
    }

    pub unsafe fn speculative_additive_safe_integer_add(&self, lhs: Type, rhs: Type) -> Type {
        self.speculative_number_add(lhs, rhs)
    }

    pub unsafe fn speculative_additive_safe_integer_subtract(&self, lhs: Type, rhs: Type) -> Type {
        self.speculative_number_subtract(lhs, rhs)
    }

    pub unsafe fn speculative_small_integer_add(&self, lhs: Type, rhs: Type) -> Type {
        let result = self.speculative_number_add(lhs, rhs);
        // If we have a Smi or Int32 feedback, the representation selection will
        // either truncate or it will check the inputs (i.e., deopt if not int32).
        // In either case the result will be in the safe integer range, so we
        // can bake in the type here. This needs to be in sync with
        // SimplifiedLowering::visit_speculative_additive_op.
        Type::intersect(result, self.cache.safe_integer_or_minus_zero, self.zone())
    }

    pub unsafe fn speculative_small_integer_subtract(&self, lhs: Type, rhs: Type) -> Type {
        let result = self.speculative_number_subtract(lhs, rhs);
        // If we have a Smi or Int32 feedback, the representation selection will
        // either truncate or it will check the inputs (i.e., deopt if not int32).
        // In either case the result will be in the safe integer range, so we
        // can bake in the type here. This needs to be in sync with
        // SimplifiedLowering::visit_speculative_additive_op.
        Type::intersect(result, self.cache.safe_integer_or_minus_zero, self.zone())
    }

    pub unsafe fn number_multiply(&self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if lhs.is(Type::nan()) || rhs.is(Type::nan()) {
            return Type::nan();
        }
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        let maybe_nan = lhs.maybe(Type::nan())
            || rhs.maybe(Type::nan())
            || (lhs.maybe(self.cache.zeroish) && (rhs.min() == -f64::INFINITY || rhs.max() == f64::INFINITY))
            || (rhs.maybe(self.cache.zeroish) && (lhs.min() == -f64::INFINITY || lhs.max() == f64::INFINITY));
        lhs = Type::intersect(lhs, Type::ordered_number(), self.zone());
        rt::dcheck!(!lhs.is_none());
        rhs = Type::intersect(rhs, Type::ordered_number(), self.zone());
        rt::dcheck!(!rhs.is_none());
        // Try to rule out -0.
        let maybe_minuszero = lhs.maybe(Type::minus_zero())
            || rhs.maybe(Type::minus_zero())
            || (lhs.maybe(self.cache.zeroish) && rhs.min() < 0.0)
            || (rhs.maybe(self.cache.zeroish) && lhs.min() < 0.0);
        if lhs.maybe(Type::minus_zero()) {
            lhs = Type::union_(lhs, self.cache.singleton_zero, self.zone());
            lhs = Type::intersect(lhs, Type::plain_number(), self.zone());
        }
        if rhs.maybe(Type::minus_zero()) {
            rhs = Type::union_(rhs, self.cache.singleton_zero, self.zone());
            rhs = Type::intersect(rhs, Type::plain_number(), self.zone());
        }
        // Compute the effective type, utilizing range information if possible.
        let mut type_: Type = if lhs.is(self.cache.integer) && rhs.is(self.cache.integer) {
            self.multiply_ranger(lhs.min(), lhs.max(), rhs.min(), rhs.max())
        } else {
            Type::ordered_number()
        };
        // Take into account the -0 and NaN information computed earlier.
        if maybe_minuszero {
            type_ = Type::union_(type_, Type::minus_zero(), self.zone());
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), self.zone());
        }
        type_
    }

    pub unsafe fn number_divide(&self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if lhs.is(Type::nan()) || rhs.is(Type::nan()) {
            return Type::nan();
        }
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        let maybe_nan = lhs.maybe(Type::nan())
            || rhs.maybe(self.cache.zeroish)
            || ((lhs.min() == -f64::INFINITY || lhs.max() == f64::INFINITY)
                && (rhs.min() == -f64::INFINITY || rhs.max() == f64::INFINITY));
        lhs = Type::intersect(lhs, Type::ordered_number(), self.zone());
        rt::dcheck!(!lhs.is_none());
        rhs = Type::intersect(rhs, Type::ordered_number(), self.zone());
        rt::dcheck!(!rhs.is_none());
        // Try to rule out -0.
        let maybe_minuszero = !lhs.is(self.cache.integer)
            || (lhs.maybe(self.cache.zeroish) && rhs.min() < 0.0)
            || (rhs.min() == -f64::INFINITY || rhs.max() == f64::INFINITY);
        // Take into account the -0 and NaN information computed earlier.
        let mut type_ = Type::plain_number();
        if maybe_minuszero {
            type_ = Type::union_(type_, Type::minus_zero(), self.zone());
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), self.zone());
        }
        type_
    }

    pub unsafe fn number_modulus(&self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        // Modulus can yield NaN if either {lhs} or {rhs} are NaN, or
        // {lhs} is not finite, or the {rhs} is a zero value.
        let maybe_nan = lhs.maybe(Type::nan())
            || rhs.maybe(self.cache.zeroish)
            || lhs.min() == -f64::INFINITY
            || lhs.max() == f64::INFINITY;
        // Deal with -0 inputs, only the signbit of {lhs} matters for the result.
        let mut maybe_minuszero = false;
        if lhs.maybe(Type::minus_zero()) {
            maybe_minuszero = true;
            lhs = Type::union_(lhs, self.cache.singleton_zero, self.zone());
        }
        if rhs.maybe(Type::minus_zero()) {
            rhs = Type::union_(rhs, self.cache.singleton_zero, self.zone());
        }
        // Rule out NaN and -0, and check what we can do with the remaining type info.
        let mut type_ = Type::none();
        lhs = Type::intersect(lhs, Type::plain_number(), self.zone());
        rhs = Type::intersect(rhs, Type::plain_number(), self.zone());
        // We can only derive a meaningful type if both {lhs} and {rhs} are inhabited,
        // and the {rhs} is not 0, otherwise the result is NaN independent of {lhs}.
        if !lhs.is_none() && !rhs.is(self.cache.singleton_zero) {
            // Determine the bounds of {lhs} and {rhs}.
            let lmin = lhs.min();
            let lmax = lhs.max();
            let rmin = rhs.min();
            let rmax = rhs.max();
            // The sign of the result is the sign of the {lhs}.
            if lmin < 0.0 {
                maybe_minuszero = true;
            }
            // For integer inputs {lhs} and {rhs} we can infer a precise type.
            if lhs.is(self.cache.integer) && rhs.is(self.cache.integer) {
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
                type_ = Type::range_f64(min, max, self.zone());
            } else {
                type_ = Type::plain_number();
            }
        }
        // Take into account the -0 and NaN information computed earlier.
        if maybe_minuszero {
            type_ = Type::union_(type_, Type::minus_zero(), self.zone());
        }
        if maybe_nan {
            type_ = Type::union_(type_, Type::nan(), self.zone());
        }
        type_
    }

    pub unsafe fn number_bitwise_or(&self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        lhs = self.number_to_int32(lhs);
        rhs = self.number_to_int32(rhs);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let lmin = lhs.min();
        let rmin = rhs.min();
        let lmax = lhs.max();
        let rmax = rhs.max();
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
        Type::range_f64(min, max, self.zone())
    }

    pub unsafe fn number_bitwise_and(&self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        lhs = self.number_to_int32(lhs);
        rhs = self.number_to_int32(rhs);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let lmin = lhs.min();
        let rmin = rhs.min();
        let lmax = lhs.max();
        let rmax = rhs.max();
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
        Type::range_f64(min, max, self.zone())
    }

    pub unsafe fn number_bitwise_xor(&self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        lhs = self.number_to_int32(lhs);
        rhs = self.number_to_int32(rhs);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let lmin = lhs.min();
        let rmin = rhs.min();
        let lmax = lhs.max();
        let rmax = rhs.max();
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

    pub unsafe fn number_shift_left(&self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        lhs = self.number_to_int32(lhs);
        rhs = self.number_to_uint32(rhs);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let min_lhs: i32 = rt::f64_to_i32(lhs.min());
        let max_lhs: i32 = rt::f64_to_i32(lhs.max());
        let mut min_rhs: u32 = rt::f64_to_u32(rhs.min());
        let mut max_rhs: u32 = rt::f64_to_u32(rhs.max());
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
        Type::range_f64(min, max, self.zone())
    }

    pub unsafe fn number_shift_right(&self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        lhs = self.number_to_int32(lhs);
        rhs = self.number_to_uint32(rhs);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let min_lhs: i32 = rt::f64_to_i32(lhs.min());
        let max_lhs: i32 = rt::f64_to_i32(lhs.max());
        let mut min_rhs: u32 = rt::f64_to_u32(rhs.min());
        let mut max_rhs: u32 = rt::f64_to_u32(rhs.max());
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
        Type::range_f64(min, max, self.zone())
    }

    pub unsafe fn number_shift_right_logical(&self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        lhs = self.number_to_uint32(lhs);
        rhs = self.number_to_uint32(rhs);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let min_lhs: u32 = rt::f64_to_u32(lhs.min());
        let max_lhs: u32 = rt::f64_to_u32(lhs.max());
        let mut min_rhs: u32 = rt::f64_to_u32(rhs.min());
        let mut max_rhs: u32 = rt::f64_to_u32(rhs.max());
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
        Type::range_f64(min, max, self.zone())
    }

    // DCHECK(lhs.Is(Type::Number()));
    // DCHECK(rhs.Is(Type::Number()));
    pub unsafe fn number_atan2(&self, lhs: Type, rhs: Type) -> Type { Type::number() }

    pub unsafe fn number_imul(&self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        // TODO(turbofan): We should be able to do better here.
        Type::signed32()
    }

    pub unsafe fn number_max(&self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if lhs.is(Type::nan()) || rhs.is(Type::nan()) {
            return Type::nan();
        }
        let mut type_ = Type::none();
        if lhs.maybe(Type::nan()) || rhs.maybe(Type::nan()) {
            type_ = Type::union_(type_, Type::nan(), self.zone());
        }
        if lhs.maybe(Type::minus_zero()) || rhs.maybe(Type::minus_zero()) {
            type_ = Type::union_(type_, Type::minus_zero(), self.zone());
            // In order to ensure monotonicity of the computation below, we additionally
            // pretend +0 is present (for simplicity on both sides).
            lhs = Type::union_(lhs, self.cache.singleton_zero, self.zone());
            rhs = Type::union_(rhs, self.cache.singleton_zero, self.zone());
        }
        if !lhs.is(self.cache.integer_or_minus_zero_or_nan) || !rhs.is(self.cache.integer_or_minus_zero_or_nan) {
            return Type::union_(type_, Type::union_(lhs, rhs, self.zone()), self.zone());
        }
        lhs = Type::intersect(lhs, self.cache.integer, self.zone());
        rhs = Type::intersect(rhs, self.cache.integer, self.zone());
        rt::dcheck!(!lhs.is_none());
        rt::dcheck!(!rhs.is_none());
        let min: f64 = rt::max(lhs.min(), rhs.min());
        let max: f64 = rt::max(lhs.max(), rhs.max());
        type_ = Type::union_(type_, Type::range_f64(min, max, self.zone()), self.zone());
        type_
    }

    pub unsafe fn number_min(&self, mut lhs: Type, mut rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if lhs.is(Type::nan()) || rhs.is(Type::nan()) {
            return Type::nan();
        }
        let mut type_ = Type::none();
        if lhs.maybe(Type::nan()) || rhs.maybe(Type::nan()) {
            type_ = Type::union_(type_, Type::nan(), self.zone());
        }
        if lhs.maybe(Type::minus_zero()) || rhs.maybe(Type::minus_zero()) {
            type_ = Type::union_(type_, Type::minus_zero(), self.zone());
            // In order to ensure monotonicity of the computation below, we additionally
            // pretend +0 is present (for simplicity on both sides).
            lhs = Type::union_(lhs, self.cache.singleton_zero, self.zone());
            rhs = Type::union_(rhs, self.cache.singleton_zero, self.zone());
        }
        if !lhs.is(self.cache.integer_or_minus_zero_or_nan) || !rhs.is(self.cache.integer_or_minus_zero_or_nan) {
            return Type::union_(type_, Type::union_(lhs, rhs, self.zone()), self.zone());
        }
        lhs = Type::intersect(lhs, self.cache.integer, self.zone());
        rhs = Type::intersect(rhs, self.cache.integer, self.zone());
        rt::dcheck!(!lhs.is_none());
        rt::dcheck!(!rhs.is_none());
        let min: f64 = rt::min(lhs.min(), rhs.min());
        let max: f64 = rt::min(lhs.max(), rhs.max());
        type_ = Type::union_(type_, Type::range_f64(min, max, self.zone()), self.zone());
        type_
    }

    pub unsafe fn number_pow(&self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        // TODO(turbofan): We should be able to do better here.
        Type::number()
    }

    pub unsafe fn speculative_number_add(&self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = self.speculative_to_number(lhs);
        rhs = self.speculative_to_number(rhs);
        self.number_add(lhs, rhs)
    }

    pub unsafe fn speculative_number_subtract(&self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = self.speculative_to_number(lhs);
        rhs = self.speculative_to_number(rhs);
        self.number_subtract(lhs, rhs)
    }

    pub unsafe fn speculative_number_multiply(&self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = self.speculative_to_number(lhs);
        rhs = self.speculative_to_number(rhs);
        self.number_multiply(lhs, rhs)
    }

    pub unsafe fn speculative_number_pow(&self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = self.speculative_to_number(lhs);
        rhs = self.speculative_to_number(rhs);
        self.number_pow(lhs, rhs)
    }

    pub unsafe fn speculative_number_divide(&self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = self.speculative_to_number(lhs);
        rhs = self.speculative_to_number(rhs);
        self.number_divide(lhs, rhs)
    }

    pub unsafe fn speculative_number_modulus(&self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = self.speculative_to_number(lhs);
        rhs = self.speculative_to_number(rhs);
        self.number_modulus(lhs, rhs)
    }

    pub unsafe fn speculative_number_bitwise_or(&self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = self.speculative_to_number(lhs);
        rhs = self.speculative_to_number(rhs);
        self.number_bitwise_or(lhs, rhs)
    }

    pub unsafe fn speculative_number_bitwise_and(&self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = self.speculative_to_number(lhs);
        rhs = self.speculative_to_number(rhs);
        self.number_bitwise_and(lhs, rhs)
    }

    pub unsafe fn speculative_number_bitwise_xor(&self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = self.speculative_to_number(lhs);
        rhs = self.speculative_to_number(rhs);
        self.number_bitwise_xor(lhs, rhs)
    }

    pub unsafe fn speculative_number_shift_left(&self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = self.speculative_to_number(lhs);
        rhs = self.speculative_to_number(rhs);
        self.number_shift_left(lhs, rhs)
    }

    pub unsafe fn speculative_number_shift_right(&self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = self.speculative_to_number(lhs);
        rhs = self.speculative_to_number(rhs);
        self.number_shift_right(lhs, rhs)
    }

    pub unsafe fn speculative_number_shift_right_logical(&self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = self.speculative_to_number(lhs);
        rhs = self.speculative_to_number(rhs);
        self.number_shift_right_logical(lhs, rhs)
    }

    pub unsafe fn int32_add(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn int32_less_than_or_equal(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn int32_sub(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn int64_add(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn int64_sub(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn load(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn uint32_div(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn uint32_less_than(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn uint32_less_than_or_equal(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn uint64_div(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn uint64_less_than(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn uint64_less_than_or_equal(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word32_and(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word32_equal(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word32_or(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word32_shl(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word32_shr(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word64_and(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word64_shl(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn word64_shr(&self, p1: Type, p2: Type) -> Type { Type::machine() }

    pub unsafe fn change_uint32_to_uint64(&self, input: Type) -> Type { Type::machine() }

    pub unsafe fn bigint_add(&self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::bigint()));
        rt::dcheck!(rhs.is(Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_bitwise_and(&self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::bigint()));
        rt::dcheck!(rhs.is(Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_bitwise_or(&self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::bigint()));
        rt::dcheck!(rhs.is(Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_bitwise_xor(&self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::bigint()));
        rt::dcheck!(rhs.is(Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_divide(&self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::bigint()));
        rt::dcheck!(rhs.is(Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_modulus(&self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::bigint()));
        rt::dcheck!(rhs.is(Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_multiply(&self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::bigint()));
        rt::dcheck!(rhs.is(Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_shift_left(&self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::bigint()));
        rt::dcheck!(rhs.is(Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_shift_right(&self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::bigint()));
        rt::dcheck!(rhs.is(Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_subtract(&self, lhs: Type, rhs: Type) -> Type {
        rt::dcheck!(lhs.is(Type::bigint()));
        rt::dcheck!(rhs.is(Type::bigint()));
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn bigint_negate(&self, type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::bigint()));
        if type_.is_none() {
            return type_;
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_add(&self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_bitwise_and(&self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_bitwise_or(&self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_bitwise_xor(&self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_divide(&self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_modulus(&self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_multiply(&self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_shift_left(&self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_shift_right(&self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_subtract(&self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::bigint()
    }

    pub unsafe fn speculative_bigint_negate(&self, type_: Type) -> Type {
        if type_.is_none() {
            return type_;
        }
        Type::bigint()
    }

    pub unsafe fn speculative_to_bigint(&self, type_: Type) -> Type {
        self.to_bigint(Type::intersect(type_, Type::bigint(), self.zone()))
    }

    pub unsafe fn speculative_to_number(&self, type_: Type) -> Type {
        self.to_number(Type::intersect(type_, Type::number_or_oddball(), self.zone()))
    }

    pub unsafe fn to_primitive(&self, type_: Type) -> Type {
        if type_.is(Type::primitive()) {
            return type_;
        }
        Type::primitive()
    }

    pub unsafe fn invert(&self, type_: Type) -> Type {
        rt::dcheck!(type_.is(Type::boolean()));
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(self.singleton_false()) {
            return self.singleton_true();
        }
        if type_.is(self.singleton_true()) {
            return self.singleton_false();
        }
        type_
    }

    pub unsafe fn invert_comparison_outcome_flags(&self, outcome: Flags<u32, u32, u32>) -> Flags<u32, u32, u32> {
        let result = Flags::<u32, u32, u32>::with_mask(0);
        if bitand_4(outcome, Self::COMPARISON_UNDEFINED).to_mask_type() != 0 {
            result.bitor_assign(Self::COMPARISON_UNDEFINED);
        }
        if bitand_4(outcome, Self::COMPARISON_TRUE).to_mask_type() != 0 {
            result.bitor_assign(Self::COMPARISON_FALSE);
        }
        if bitand_4(outcome, Self::COMPARISON_FALSE).to_mask_type() != 0 {
            result.bitor_assign(Self::COMPARISON_TRUE);
        }
        result
    }

    pub unsafe fn falsify_undefined(&self, outcome: Flags<u32, u32, u32>) -> Type {
        if bitand_4(outcome, Self::COMPARISON_FALSE).to_mask_type() != 0
            || bitand_4(outcome, Self::COMPARISON_UNDEFINED).to_mask_type() != 0
        {
            return if bitand_4(outcome, Self::COMPARISON_TRUE).to_mask_type() != 0 {
                Type::boolean()
            } else {
                self.singleton_false()
            };
        }
        // Type should be non empty, so we know it should be true.
        // DCHECK_NE(0, outcome & COMPARISON_TRUE);
        self.singleton_true()
    }
}

pub unsafe fn js_type(type_: Type) -> Type {
    if type_.is(Type::boolean()) {
        return Type::boolean();
    }
    if type_.is(Type::string()) {
        return Type::string();
    }
    if type_.is(Type::number()) {
        return Type::number();
    }
    if type_.is(Type::bigint()) {
        return Type::bigint();
    }
    if type_.is(Type::undefined()) {
        return Type::undefined();
    }
    if type_.is(Type::null()) {
        return Type::null();
    }
    if type_.is(Type::symbol()) {
        return Type::symbol();
    }
    if type_.is(Type::receiver()) {
        // JS "Object"
        return Type::receiver();
    }
    Type::any()
}

impl OperationTyper {
    /// Comparison operators.
    pub unsafe fn same_value(&self, lhs: Type, rhs: Type) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !js_type(lhs).maybe(js_type(rhs)) {
            return self.singleton_false();
        }
        if lhs.is(Type::nan()) {
            if rhs.is(Type::nan()) {
                return self.singleton_true();
            }
            if !rhs.maybe(Type::nan()) {
                return self.singleton_false();
            }
        } else if rhs.is(Type::nan()) {
            if !lhs.maybe(Type::nan()) {
                return self.singleton_false();
            }
        }
        if lhs.is(Type::minus_zero()) {
            if rhs.is(Type::minus_zero()) {
                return self.singleton_true();
            }
            if !rhs.maybe(Type::minus_zero()) {
                return self.singleton_false();
            }
        } else if rhs.is(Type::minus_zero()) {
            if !lhs.maybe(Type::minus_zero()) {
                return self.singleton_false();
            }
        }
        if lhs.is(Type::ordered_number())
            && rhs.is(Type::ordered_number())
            && (lhs.max() < rhs.min() || lhs.min() > rhs.max())
        {
            return self.singleton_false();
        }
        Type::boolean()
    }

    pub unsafe fn same_value_numbers_only(&self, lhs: Type, rhs: Type) -> Type {
        // SameValue and SamevalueNumbersOnly only differ in treatment of
        // strings and biginits. Since the SameValue typer does not do anything
        // special about strings or bigints, we can just use it here.
        self.same_value(lhs, rhs)
    }

    pub unsafe fn strict_equal(&self, lhs: Type, rhs: Type) -> Type {
        check!(!lhs.is_none(), c"!lhs.IsNone()");
        check!(!rhs.is_none(), c"!rhs.IsNone()");
        if !js_type(lhs).maybe(js_type(rhs)) {
            return self.singleton_false();
        }
        if lhs.is(Type::nan()) || rhs.is(Type::nan()) {
            return self.singleton_false();
        }
        if lhs.is(Type::number()) && rhs.is(Type::number()) && (lhs.max() < rhs.min() || lhs.min() > rhs.max()) {
            return self.singleton_false();
        }
        if lhs.is_singleton() && rhs.is(lhs) {
            // Types are equal and are inhabited only by a single semantic value,
            // which is not nan due to the earlier check.
            rt::dcheck!(lhs.is(rhs));
            return self.singleton_true();
        }
        if (lhs.is(Type::unique()) || rhs.is(Type::unique())) && !lhs.maybe(rhs) {
            // One of the inputs has a canonical representation but types don't overlap.
            return self.singleton_false();
        }
        Type::boolean()
    }

    /// Check operators.
    pub unsafe fn check_bounds(&self, mut index: Type, length: Type) -> Type {
        rt::dcheck!(length.is(self.cache.positive_safe_integer));
        if length.is(self.cache.singleton_zero) {
            return Type::none();
        }
        let upper_bound = Type::range_f64(0.0, length.max() - 1.0, self.zone());
        if index.maybe(Type::string()) {
            return upper_bound;
        }
        if index.maybe(Type::minus_zero()) {
            index = Type::union_(index, self.cache.singleton_zero, self.zone());
        }
        Type::intersect(index, upper_bound, self.zone())
    }

    pub unsafe fn check_float64_hole(&self, mut type_: Type) -> Type {
        if type_.maybe(Type::hole()) {
            // Turn a "hole" into undefined.

            type_ = Type::intersect(type_, Type::number_or_undefined(), self.zone());
            type_ = Type::union_(type_, Type::undefined(), self.zone());
        }
        type_
    }

    pub unsafe fn check_number(&self, type_: Type) -> Type { Type::intersect(type_, Type::number(), self.zone()) }

    pub unsafe fn check_number_or_undefined(&self, type_: Type) -> Type {
        Type::intersect(type_, Type::number_or_undefined(), self.zone())
    }

    pub unsafe fn check_number_fits_int32(&self, type_: Type) -> Type {
        Type::intersect(type_, Type::signed32(), self.zone())
    }

    pub unsafe fn type_type_guard(&self, sigma_op: Ptr<Operator>, input: Type) -> Type {
        Type::intersect(input, type_guard_type_of(sigma_op), self.zone())
    }

    pub unsafe fn convert_tagged_hole_to_undefined(&self, input: Type) -> Type {
        if input.maybe(Type::hole()) {
            // Turn a "hole" into undefined.
            let type_ = Type::intersect(input, Type::non_internal(), self.zone());
            return Type::union_(type_, Type::undefined(), self.zone());
        }
        input
    }

    pub unsafe fn to_boolean(&self, type_: Type) -> Type {
        if type_.is(Type::boolean()) {
            return type_;
        }
        if type_.is(self.falsish) {
            return self.singleton_false;
        }
        if type_.is(self.truish) {
            return self.singleton_true;
        }
        if type_.is(Type::number()) {
            return self.number_to_boolean(type_);
        }
        Type::boolean()
    }
}
