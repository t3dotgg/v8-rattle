// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/operation-typer.cc, src/compiler/operation-typer.h

use crate::lib::__math::abs::abs_f64;
use crate::lib::__math::traits::isnan_f64;
use crate::src::base::flags::{Flags, base_op_and_T_T_26ac5};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{kMaxInt, kMaxUInt32, kMinInt};
use crate::src::compiler::common_operator::TypeGuardTypeOf;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::zone::zone::Zone;

impl OperationTyper {
    pub unsafe fn ctor(this: *mut Self, broker: *mut JSHeapBroker, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).cache_ = TypeCache::Get();
        (*this).infinity_ = Type::new();
        (*this).minus_infinity_ = Type::new();
        (*this).singleton_NaN_string_ = Type::new();
        (*this).singleton_zero_string_ = Type::new();
        (*this).singleton_false_ = Type::new();
        (*this).singleton_true_ = Type::new();
        (*this).signed32ish_ = Type::new();
        (*this).unsigned32ish_ = Type::new();
        (*this).singleton_empty_string_ = Type::new();
        (*this).truish_ = Type::new();
        (*this).falsish_ = Type::new();
        (*this).infinity_ = Type::Constant(f64::INFINITY, zone);
        (*this).minus_infinity_ = Type::Constant(-f64::INFINITY, zone);
        let truncating_to_zero = Type::MinusZeroOrNaN();
        (*this).singleton_empty_string_ = Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
            broker,
            JSHeapBroker::empty_string(broker).base.base.base.base,
            zone,
        );
        (*this).singleton_NaN_string_ = Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
            broker,
            JSHeapBroker::NaN_string(broker).base.base.base.base,
            zone,
        );
        (*this).singleton_zero_string_ = Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
            broker,
            JSHeapBroker::zero_string(broker).base.base.base.base,
            zone,
        );
        (*this).singleton_false_ =
            Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(broker, JSHeapBroker::false_value(broker).base, zone);
        (*this).singleton_true_ =
            Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(broker, JSHeapBroker::true_value(broker).base, zone);
        (*this).signed32ish_ = Type::Union(Type::Signed32(), truncating_to_zero, zone);
        (*this).unsigned32ish_ = Type::Union(Type::Unsigned32(), truncating_to_zero, zone);
        (*this).falsish_ = Type::Union(
            Type::Undetectable(),
            Type::Union(
                Type::Union((*this).singleton_false_, (*(*this).cache_).kZeroish, zone),
                (*this).singleton_empty_string_,
                zone,
            ),
            zone,
        );
        (*this).truish_ =
            Type::Union((*this).singleton_true_, Type::Union(Type::DetectableReceiver(), Type::Symbol(), zone), zone);
    }

    /// Typing Phi.
    pub unsafe fn Merge(this: *mut Self, left: Type, right: Type) -> Type { Type::Union(left, right, Self::zone(this)) }

    pub unsafe fn WeakenRange(this: *mut Self, previous_range: Type, current_range: Type) -> Type {
        const {
            assert!(
                rt::len(OperationTyper_WeakenRange_kWeakenMinLimits.p())
                    == rt::len(OperationTyper_WeakenRange_kWeakenMaxLimits.p())
            )
        };
        let current_min = Type::Min(&raw const current_range);
        let mut new_min = current_min;
        // Find the closest lower entry in the list of allowed
        // minima (or negative infinity if there is no such entry).
        if current_min != Type::Min(&raw const previous_range) {
            new_min = -f64::INFINITY;
            for min in rt::values_in(OperationTyper_WeakenRange_kWeakenMinLimits.p()) {
                if min <= current_min {
                    new_min = min;
                    break;
                }
            }
        }
        let current_max = Type::Max(&raw const current_range);
        let mut new_max = current_max;
        // Find the closest greater entry in the list of allowed
        // maxima (or infinity if there is no such entry).
        if current_max != Type::Max(&raw const previous_range) {
            new_max = f64::INFINITY;
            for max in rt::values_in(OperationTyper_WeakenRange_kWeakenMaxLimits.p()) {
                if max >= current_max {
                    new_max = max;
                    break;
                }
            }
        }
        Type::Range_f64(new_min, new_max, Self::zone(this))
    }
}

pub static OperationTyper_WeakenRange_kWeakenMinLimits: rt::Const<[f64; 24]> = rt::Const::new([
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

pub static OperationTyper_WeakenRange_kWeakenMaxLimits: rt::Const<[f64; 24]> = rt::Const::new([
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
    pub unsafe fn Rangify(this: *mut Self, type_: Type) -> Type {
        if type_.IsRange() {
            // Shortcut.
            return type_;
        }
        if !Type::Is(&raw const type_, (*(*this).cache_).kInteger) {
            // Give up on non-integer types.
            return type_;
        }
        Type::Range_f64(Type::Min(&raw const type_), Type::Max(&raw const type_), Self::zone(this))
    }
}

/// Returns the array's least element, ignoring NaN.
/// There must be at least one non-NaN element.
/// Any -0 is converted to 0.
pub unsafe fn array_min(a: *mut f64, n: usize) -> f64 {
    let mut x: f64 = f64::INFINITY;
    for i in 0..n {
        if !isnan_f64(*a.add(i)) {
            x = rt::min(*a.add(i), x);
        }
    }
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

/// Returns the array's greatest element, ignoring NaN.
/// There must be at least one non-NaN element.
/// Any -0 is converted to 0.
pub unsafe fn array_max(a: *mut f64, n: usize) -> f64 {
    let mut x: f64 = -f64::INFINITY;
    for i in 0..n {
        if !isnan_f64(*a.add(i)) {
            x = rt::max(*a.add(i), x);
        }
    }
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

impl OperationTyper {
    pub unsafe fn AddRanger(this: *mut Self, lhs_min: f64, lhs_max: f64, rhs_min: f64, rhs_max: f64) -> Type {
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
            return Type::NaN();
        }
        let mut type_ = Type::Range_f64(
            array_min(&raw mut results as *mut f64, 4),
            array_max(&raw mut results as *mut f64, 4),
            Self::zone(this),
        );
        if nans > 0 {
            type_ = Type::Union(type_, Type::NaN(), Self::zone(this));
        }
        // Examples:
        //   [-inf, -inf] + [+inf, +inf] = NaN
        //   [-inf, -inf] + [n, +inf] = [-inf, -inf] \/ NaN
        //   [-inf, +inf] + [n, +inf] = [-inf, +inf] \/ NaN
        //   [-inf, m] + [n, +inf] = [-inf, +inf] \/ NaN
        type_
    }

    pub unsafe fn SubtractRanger(this: *mut Self, lhs_min: f64, lhs_max: f64, rhs_min: f64, rhs_max: f64) -> Type {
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
            return Type::NaN();
        }
        let type_ = Type::Range_f64(
            array_min(&raw mut results as *mut f64, 4),
            array_max(&raw mut results as *mut f64, 4),
            Self::zone(this),
        );
        if nans == 0 { type_ } else { Type::Union(type_, Type::NaN(), Self::zone(this)) }
    }

    pub unsafe fn MultiplyRanger(this: *mut Self, lhs_min: f64, lhs_max: f64, rhs_min: f64, rhs_max: f64) -> Type {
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
                return (*(*this).cache_).kIntegerOrMinusZeroOrNaN;
            }
        }
        let min = array_min(&raw mut results as *mut f64, 4);
        let max = array_max(&raw mut results as *mut f64, 4);
        let mut type_ = Type::Range_f64(min, max, Self::zone(this));
        if min <= 0.0 && 0.0 <= max && (lhs_min < 0.0 || rhs_min < 0.0) {
            type_ = Type::Union(type_, Type::MinusZero(), Self::zone(this));
        }
        // 0 * V8_INFINITY is NaN, regardless of sign
        if ((lhs_min == -f64::INFINITY || lhs_max == f64::INFINITY) && (rhs_min <= 0.0 && 0.0 <= rhs_max))
            || ((rhs_min == -f64::INFINITY || rhs_max == f64::INFINITY) && (lhs_min <= 0.0 && 0.0 <= lhs_max))
        {
            type_ = Type::Union(type_, Type::NaN(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn ConvertReceiver(this: *mut Self, mut type_: Type) -> Type {
        if Type::Is(&raw const type_, Type::Receiver()) {
            return type_;
        }
        let maybe_primitive = Type::Maybe(&raw const type_, Type::Primitive());
        type_ = Type::Intersect(type_, Type::Receiver(), Self::zone(this));
        if maybe_primitive {
            // ConvertReceiver maps null and undefined to the JSGlobalProxy of the
            // target function, and all other primitives are wrapped into a
            // JSPrimitiveWrapper.
            type_ = Type::Union(type_, Type::StringWrapperOrOtherObject(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn ToNumber(this: *mut Self, mut type_: Type) -> Type {
        if Type::Is(&raw const type_, Type::Number()) {
            return type_;
        }
        // If {type} includes any receivers, we cannot tell what kind of
        // Number their callbacks might produce. Similarly in the case
        // where {type} includes String, it's not possible at this point
        // to tell which exact numbers are going to be produced.
        if Type::Maybe(&raw const type_, Type::StringOrReceiver()) {
            return Type::Number();
        }
        // Both Symbol and BigInt primitives will cause exceptions
        // to be thrown from ToNumber conversions, so they don't
        // contribute to the resulting type anyways.
        type_ = Type::Intersect(type_, Type::PlainPrimitive(), Self::zone(this));
        // This leaves us with Number\/Oddball, so deal with the individual
        // Oddball primitives below.
        if Type::Maybe(&raw const type_, Type::Null()) {
            // ToNumber(null) => +0
            type_ = Type::Union(type_, (*(*this).cache_).kSingletonZero, Self::zone(this));
        }
        if Type::Maybe(&raw const type_, Type::Undefined()) {
            // ToNumber(undefined) => NaN
            type_ = Type::Union(type_, Type::NaN(), Self::zone(this));
        }
        if Type::Maybe(&raw const type_, (*this).singleton_false_) {
            // ToNumber(false) => +0
            type_ = Type::Union(type_, (*(*this).cache_).kSingletonZero, Self::zone(this));
        }
        if Type::Maybe(&raw const type_, (*this).singleton_true_) {
            // ToNumber(true) => +1
            type_ = Type::Union(type_, (*(*this).cache_).kSingletonOne, Self::zone(this));
        }
        Type::Intersect(type_, Type::Number(), Self::zone(this))
    }

    pub unsafe fn ToNumberConvertBigInt(this: *mut Self, mut type_: Type) -> Type {
        // If the {type} includes any receivers, then the callbacks
        // might actually produce BigInt primitive values here.
        let maybe_bigint =
            Type::Maybe(&raw const type_, Type::BigInt()) || Type::Maybe(&raw const type_, Type::Receiver());
        type_ = Self::ToNumber(this, Type::Intersect(type_, Type::NonBigInt(), Self::zone(this)));
        // Any BigInt is rounded to an integer Number in the range [-inf, inf].
        if maybe_bigint { Type::Union(type_, (*(*this).cache_).kInteger, Self::zone(this)) } else { type_ }
    }

    pub unsafe fn ToBigInt(this: *mut Self, type_: Type) -> Type {
        if Type::Is(&raw const type_, Type::BigInt()) {
            return type_;
        }
        Type::BigInt()
    }

    pub unsafe fn ToBigIntConvertNumber(this: *mut Self, mut type_: Type) -> Type {
        if Type::Is(&raw const type_, Type::Unsigned32OrMinusZero()) {
            return Type::UnsignedBigInt63();
        } else if Type::Is(&raw const type_, Type::Signed32OrMinusZero()) {
            return Type::SignedBigInt64();
        }
        let maybe_number =
            Type::Maybe(&raw const type_, Type::Number()) || Type::Maybe(&raw const type_, Type::Receiver());
        type_ = Self::ToBigInt(this, Type::Intersect(type_, Type::NonNumber(), Self::zone(this)));
        if maybe_number { Type::Union(type_, Type::BigInt(), Self::zone(this)) } else { type_ }
    }

    pub unsafe fn ToNumeric(this: *mut Self, mut type_: Type) -> Type {
        // If the {type} includes any receivers, then the callbacks
        // might actually produce BigInt primitive values here.
        if Type::Maybe(&raw const type_, Type::Receiver()) {
            type_ = Type::Union(type_, Type::BigInt(), Self::zone(this));
        }
        Type::Union(
            Self::ToNumber(this, Type::Intersect(type_, Type::NonBigInt(), Self::zone(this))),
            Type::Intersect(type_, Type::BigInt(), Self::zone(this)),
            Self::zone(this),
        )
    }

    pub unsafe fn NumberAbs(this: *mut Self, mut type_: Type) -> Type {
        if type_.IsNone() {
            return type_;
        }
        let maybe_nan = Type::Maybe(&raw const type_, Type::NaN());
        let maybe_minuszero = Type::Maybe(&raw const type_, Type::MinusZero());
        type_ = Type::Intersect(type_, Type::PlainNumber(), Self::zone(this));
        if !type_.IsNone() {
            let max = Type::Max(&raw const type_);
            let min = Type::Min(&raw const type_);
            if min < 0.0 {
                if Type::Is(&raw const type_, (*(*this).cache_).kInteger) {
                    type_ = Type::Range_f64(0.0, rt::max(rt::math::fabs(min), rt::math::fabs(max)), Self::zone(this));
                } else {
                    type_ = Type::PlainNumber();
                }
            }
        }
        if maybe_minuszero {
            type_ = Type::Union(type_, (*(*this).cache_).kSingletonZero, Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::Union(type_, Type::NaN(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn NumberAcos(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberAcosh(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberAsin(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberAsinh(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberAtan(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberAtanh(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberCbrt(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberCeil(this: *mut Self, mut type_: Type) -> Type {
        if Type::Is(&raw const type_, (*(*this).cache_).kIntegerOrMinusZeroOrNaN) {
            return type_;
        }
        type_ = Type::Intersect(type_, Type::NaN(), Self::zone(this));
        type_ = Type::Union(type_, (*(*this).cache_).kIntegerOrMinusZero, Self::zone(this));
        type_
    }

    pub unsafe fn NumberClz32(this: *mut Self, type_: Type) -> Type { (*(*this).cache_).kZeroToThirtyTwo }

    pub unsafe fn NumberCos(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberCosh(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberExp(this: *mut Self, type_: Type) -> Type {
        Type::Union(Type::PlainNumber(), Type::NaN(), Self::zone(this))
    }

    pub unsafe fn NumberExpm1(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberFloor(this: *mut Self, mut type_: Type) -> Type {
        if Type::Is(&raw const type_, (*(*this).cache_).kIntegerOrMinusZeroOrNaN) {
            return type_;
        }
        type_ = Type::Intersect(type_, Type::MinusZeroOrNaN(), Self::zone(this));
        type_ = Type::Union(type_, (*(*this).cache_).kInteger, Self::zone(this));
        type_
    }

    pub unsafe fn NumberFround(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberLog(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberLog1p(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberLog2(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberLog10(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberRound(this: *mut Self, mut type_: Type) -> Type {
        if Type::Is(&raw const type_, (*(*this).cache_).kIntegerOrMinusZeroOrNaN) {
            return type_;
        }
        type_ = Type::Intersect(type_, Type::NaN(), Self::zone(this));
        type_ = Type::Union(type_, (*(*this).cache_).kIntegerOrMinusZero, Self::zone(this));
        type_
    }

    pub unsafe fn NumberSign(this: *mut Self, mut type_: Type) -> Type {
        if Type::Is(&raw const type_, (*(*this).cache_).kZeroish) {
            return type_;
        }
        let maybe_minuszero = Type::Maybe(&raw const type_, Type::MinusZero());
        let maybe_nan = Type::Maybe(&raw const type_, Type::NaN());
        type_ = Type::Intersect(type_, Type::PlainNumber(), Self::zone(this));
        if type_.IsNone() {
            // Do nothing.
        } else if Type::Max(&raw const type_) < 0.0 {
            type_ = (*(*this).cache_).kSingletonMinusOne;
        } else if Type::Max(&raw const type_) <= 0.0 {
            type_ = (*(*this).cache_).kMinusOneOrZero;
        } else if Type::Min(&raw const type_) > 0.0 {
            type_ = (*(*this).cache_).kSingletonOne;
        } else if Type::Min(&raw const type_) >= 0.0 {
            type_ = (*(*this).cache_).kZeroOrOne;
        } else {
            type_ = Type::Range_f64(-1.0, 1.0, Self::zone(this));
        }
        if maybe_minuszero {
            type_ = Type::Union(type_, Type::MinusZero(), Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::Union(type_, Type::NaN(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn NumberSin(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberSinh(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberSqrt(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberTan(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberTanh(this: *mut Self, type_: Type) -> Type { Type::Number() }

    pub unsafe fn NumberTrunc(this: *mut Self, mut type_: Type) -> Type {
        if Type::Is(&raw const type_, (*(*this).cache_).kIntegerOrMinusZeroOrNaN) {
            return type_;
        }
        type_ = Type::Intersect(type_, Type::NaN(), Self::zone(this));
        type_ = Type::Union(type_, (*(*this).cache_).kIntegerOrMinusZero, Self::zone(this));
        type_
    }

    pub unsafe fn NumberToBoolean(this: *mut Self, type_: Type) -> Type {
        if type_.IsNone() {
            return type_;
        }
        if Type::Is(&raw const type_, (*(*this).cache_).kZeroish) {
            return (*this).singleton_false_;
        }
        if Type::Is(&raw const type_, Type::PlainNumber())
            && (Type::Max(&raw const type_) < 0.0 || 0.0 < Type::Min(&raw const type_))
        {
            // Ruled out nan, -0 and +0.
            return (*this).singleton_true_;
        }
        Type::Boolean()
    }

    pub unsafe fn NumberToInt32(this: *mut Self, type_: Type) -> Type {
        if Type::Is(&raw const type_, Type::Signed32()) {
            return type_;
        }
        if Type::Is(&raw const type_, (*(*this).cache_).kZeroish) {
            return (*(*this).cache_).kSingletonZero;
        }
        if Type::Is(&raw const type_, (*this).signed32ish_) {
            return Type::Intersect(
                Type::Union(type_, (*(*this).cache_).kSingletonZero, Self::zone(this)),
                Type::Signed32(),
                Self::zone(this),
            );
        }
        Type::Signed32()
    }

    pub unsafe fn NumberToString(this: *mut Self, type_: Type) -> Type {
        if type_.IsNone() {
            return type_;
        }
        if Type::Is(&raw const type_, Type::NaN()) {
            return (*this).singleton_NaN_string_;
        }
        if Type::Is(&raw const type_, (*(*this).cache_).kZeroOrMinusZero) {
            return (*this).singleton_zero_string_;
        }
        Type::String_()
    }

    pub unsafe fn NumberToUint32(this: *mut Self, type_: Type) -> Type {
        if Type::Is(&raw const type_, Type::Unsigned32()) {
            return type_;
        }
        if Type::Is(&raw const type_, (*(*this).cache_).kZeroish) {
            return (*(*this).cache_).kSingletonZero;
        }
        if Type::Is(&raw const type_, (*this).unsigned32ish_) {
            return Type::Intersect(
                Type::Union(type_, (*(*this).cache_).kSingletonZero, Self::zone(this)),
                Type::Unsigned32(),
                Self::zone(this),
            );
        }
        Type::Unsigned32()
    }

    pub unsafe fn NumberToUint8Clamped(this: *mut Self, type_: Type) -> Type {
        if Type::Is(&raw const type_, (*(*this).cache_).kUint8) {
            return type_;
        }
        (*(*this).cache_).kUint8
    }

    pub unsafe fn Integral32OrMinusZeroToBigInt(this: *mut Self, type_: Type) -> Type {
        if Type::Is(&raw const type_, Type::Unsigned32OrMinusZero()) {
            return Type::UnsignedBigInt63();
        }
        if Type::Is(&raw const type_, Type::Signed32OrMinusZero()) {
            return Type::SignedBigInt64();
        }
        Type::BigInt()
    }

    pub unsafe fn NumberSilenceNaN(this: *mut Self, type_: Type) -> Type {
        // TODO(jarin): This is a terrible hack; we definitely need a dedicated type
        // for the hole (tagged and/or double). Otherwise if the input is the hole
        // NaN constant, we'd just eliminate this node in JSTypedLowering.

        if Type::Maybe(&raw const type_, Type::Undefined()) {
            return Type::NumberOrUndefined();
        }
        if Type::Maybe(&raw const type_, Type::NaN()) {
            return Type::Number();
        }
        type_
    }

    pub unsafe fn SpeculativeBigIntAsIntN(this: *mut Self, p1: Type) -> Type { Type::SignedBigInt64() }

    pub unsafe fn SpeculativeBigIntAsUintN(this: *mut Self, p1: Type) -> Type { Type::UnsignedBigInt64() }

    pub unsafe fn CheckBigInt(this: *mut Self, type_: Type) -> Type { Type::BigInt() }

    pub unsafe fn CheckedBigIntToBigInt64(this: *mut Self, type_: Type) -> Type { Type::SignedBigInt64() }

    pub unsafe fn NumberAdd(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        let mut maybe_nan = Type::Maybe(&raw const lhs, Type::NaN()) || Type::Maybe(&raw const rhs, Type::NaN());
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero = true;
        if Type::Maybe(&raw const lhs, Type::MinusZero()) {
            lhs = Type::Union(lhs, (*(*this).cache_).kSingletonZero, Self::zone(this));
        } else {
            maybe_minuszero = false;
        }
        if Type::Maybe(&raw const rhs, Type::MinusZero()) {
            rhs = Type::Union(rhs, (*(*this).cache_).kSingletonZero, Self::zone(this));
        } else {
            maybe_minuszero = false;
        }
        // We can give more precise types for integers.
        let mut type_ = Type::None_();
        lhs = Type::Intersect(lhs, Type::PlainNumber(), Self::zone(this));
        rhs = Type::Intersect(rhs, Type::PlainNumber(), Self::zone(this));
        if !lhs.IsNone() && !rhs.IsNone() {
            if Type::Is(&raw const lhs, (*(*this).cache_).kInteger)
                && Type::Is(&raw const rhs, (*(*this).cache_).kInteger)
            {
                type_ = Self::AddRanger(
                    this,
                    Type::Min(&raw const lhs),
                    Type::Max(&raw const lhs),
                    Type::Min(&raw const rhs),
                    Type::Max(&raw const rhs),
                );
            } else {
                if (Type::Maybe(&raw const lhs, (*this).minus_infinity_)
                    && Type::Maybe(&raw const rhs, (*this).infinity_))
                    || (Type::Maybe(&raw const rhs, (*this).minus_infinity_)
                        && Type::Maybe(&raw const lhs, (*this).infinity_))
                {
                    maybe_nan = true;
                }
                type_ = Type::PlainNumber();
            }
        }
        // Take into account the -0 and NaN information computed earlier.
        if maybe_minuszero {
            type_ = Type::Union(type_, Type::MinusZero(), Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::Union(type_, Type::NaN(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn NumberSubtract(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        let mut maybe_nan = Type::Maybe(&raw const lhs, Type::NaN()) || Type::Maybe(&raw const rhs, Type::NaN());
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero = false;
        if Type::Maybe(&raw const lhs, Type::MinusZero()) {
            lhs = Type::Union(lhs, (*(*this).cache_).kSingletonZero, Self::zone(this));
            maybe_minuszero = Type::Maybe(&raw const rhs, (*(*this).cache_).kSingletonZero);
        }
        if Type::Maybe(&raw const rhs, Type::MinusZero()) {
            rhs = Type::Union(rhs, (*(*this).cache_).kSingletonZero, Self::zone(this));
        }
        // We can give more precise types for integers.
        let mut type_ = Type::None_();
        lhs = Type::Intersect(lhs, Type::PlainNumber(), Self::zone(this));
        rhs = Type::Intersect(rhs, Type::PlainNumber(), Self::zone(this));
        if !lhs.IsNone() && !rhs.IsNone() {
            if Type::Is(&raw const lhs, (*(*this).cache_).kInteger)
                && Type::Is(&raw const rhs, (*(*this).cache_).kInteger)
            {
                type_ = Self::SubtractRanger(
                    this,
                    Type::Min(&raw const lhs),
                    Type::Max(&raw const lhs),
                    Type::Min(&raw const rhs),
                    Type::Max(&raw const rhs),
                );
            } else {
                if (Type::Maybe(&raw const lhs, (*this).infinity_) && Type::Maybe(&raw const rhs, (*this).infinity_))
                    || (Type::Maybe(&raw const rhs, (*this).minus_infinity_)
                        && Type::Maybe(&raw const lhs, (*this).minus_infinity_))
                {
                    maybe_nan = true;
                }
                type_ = Type::PlainNumber();
            }
        }
        // Take into account the -0 and NaN information computed earlier.
        if maybe_minuszero {
            type_ = Type::Union(type_, Type::MinusZero(), Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::Union(type_, Type::NaN(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn SpeculativeAdditiveSafeIntegerAdd(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        Self::SpeculativeNumberAdd(this, lhs, rhs)
    }

    pub unsafe fn SpeculativeAdditiveSafeIntegerSubtract(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        Self::SpeculativeNumberSubtract(this, lhs, rhs)
    }

    pub unsafe fn SpeculativeSmallIntegerAdd(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        let result = Self::SpeculativeNumberAdd(this, lhs, rhs);
        // If we have a Smi or Int32 feedback, the representation selection will
        // either truncate or it will check the inputs (i.e., deopt if not int32).
        // In either case the result will be in the safe integer range, so we
        // can bake in the type here. This needs to be in sync with
        // SimplifiedLowering::VisitSpeculativeAdditiveOp.
        Type::Intersect(result, (*(*this).cache_).kSafeIntegerOrMinusZero, Self::zone(this))
    }

    pub unsafe fn SpeculativeSmallIntegerSubtract(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        let result = Self::SpeculativeNumberSubtract(this, lhs, rhs);
        // If we have a Smi or Int32 feedback, the representation selection will
        // either truncate or it will check the inputs (i.e., deopt if not int32).
        // In either case the result will be in the safe integer range, so we
        // can bake in the type here. This needs to be in sync with
        // SimplifiedLowering::VisitSpeculativeAdditiveOp.
        Type::Intersect(result, (*(*this).cache_).kSafeIntegerOrMinusZero, Self::zone(this))
    }

    pub unsafe fn NumberMultiply(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        if Type::Is(&raw const lhs, Type::NaN()) || Type::Is(&raw const rhs, Type::NaN()) {
            return Type::NaN();
        }
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        let maybe_nan = Type::Maybe(&raw const lhs, Type::NaN())
            || Type::Maybe(&raw const rhs, Type::NaN())
            || (Type::Maybe(&raw const lhs, (*(*this).cache_).kZeroish)
                && (Type::Min(&raw const rhs) == -f64::INFINITY || Type::Max(&raw const rhs) == f64::INFINITY))
            || (Type::Maybe(&raw const rhs, (*(*this).cache_).kZeroish)
                && (Type::Min(&raw const lhs) == -f64::INFINITY || Type::Max(&raw const lhs) == f64::INFINITY));
        lhs = Type::Intersect(lhs, Type::OrderedNumber(), Self::zone(this));
        rhs = Type::Intersect(rhs, Type::OrderedNumber(), Self::zone(this));
        // Try to rule out -0.
        let maybe_minuszero = Type::Maybe(&raw const lhs, Type::MinusZero())
            || Type::Maybe(&raw const rhs, Type::MinusZero())
            || (Type::Maybe(&raw const lhs, (*(*this).cache_).kZeroish) && Type::Min(&raw const rhs) < 0.0)
            || (Type::Maybe(&raw const rhs, (*(*this).cache_).kZeroish) && Type::Min(&raw const lhs) < 0.0);
        if Type::Maybe(&raw const lhs, Type::MinusZero()) {
            lhs = Type::Union(lhs, (*(*this).cache_).kSingletonZero, Self::zone(this));
            lhs = Type::Intersect(lhs, Type::PlainNumber(), Self::zone(this));
        }
        if Type::Maybe(&raw const rhs, Type::MinusZero()) {
            rhs = Type::Union(rhs, (*(*this).cache_).kSingletonZero, Self::zone(this));
            rhs = Type::Intersect(rhs, Type::PlainNumber(), Self::zone(this));
        }
        // Compute the effective type, utilizing range information if possible.
        let mut type_: Type = if Type::Is(&raw const lhs, (*(*this).cache_).kInteger)
            && Type::Is(&raw const rhs, (*(*this).cache_).kInteger)
        {
            Self::MultiplyRanger(
                this,
                Type::Min(&raw const lhs),
                Type::Max(&raw const lhs),
                Type::Min(&raw const rhs),
                Type::Max(&raw const rhs),
            )
        } else {
            Type::OrderedNumber()
        };
        // Take into account the -0 and NaN information computed earlier.
        if maybe_minuszero {
            type_ = Type::Union(type_, Type::MinusZero(), Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::Union(type_, Type::NaN(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn NumberDivide(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        if Type::Is(&raw const lhs, Type::NaN()) || Type::Is(&raw const rhs, Type::NaN()) {
            return Type::NaN();
        }
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        let maybe_nan = Type::Maybe(&raw const lhs, Type::NaN())
            || Type::Maybe(&raw const rhs, (*(*this).cache_).kZeroish)
            || ((Type::Min(&raw const lhs) == -f64::INFINITY || Type::Max(&raw const lhs) == f64::INFINITY)
                && (Type::Min(&raw const rhs) == -f64::INFINITY || Type::Max(&raw const rhs) == f64::INFINITY));
        lhs = Type::Intersect(lhs, Type::OrderedNumber(), Self::zone(this));
        rhs = Type::Intersect(rhs, Type::OrderedNumber(), Self::zone(this));
        // Try to rule out -0.
        let maybe_minuszero = !Type::Is(&raw const lhs, (*(*this).cache_).kInteger)
            || (Type::Maybe(&raw const lhs, (*(*this).cache_).kZeroish) && Type::Min(&raw const rhs) < 0.0)
            || (Type::Min(&raw const rhs) == -f64::INFINITY || Type::Max(&raw const rhs) == f64::INFINITY);
        // Take into account the -0 and NaN information computed earlier.
        let mut type_ = Type::PlainNumber();
        if maybe_minuszero {
            type_ = Type::Union(type_, Type::MinusZero(), Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::Union(type_, Type::NaN(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn NumberModulus(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        // Modulus can yield NaN if either {lhs} or {rhs} are NaN, or
        // {lhs} is not finite, or the {rhs} is a zero value.
        let maybe_nan = Type::Maybe(&raw const lhs, Type::NaN())
            || Type::Maybe(&raw const rhs, (*(*this).cache_).kZeroish)
            || Type::Min(&raw const lhs) == -f64::INFINITY
            || Type::Max(&raw const lhs) == f64::INFINITY;
        // Deal with -0 inputs, only the signbit of {lhs} matters for the result.
        let mut maybe_minuszero = false;
        if Type::Maybe(&raw const lhs, Type::MinusZero()) {
            maybe_minuszero = true;
            lhs = Type::Union(lhs, (*(*this).cache_).kSingletonZero, Self::zone(this));
        }
        if Type::Maybe(&raw const rhs, Type::MinusZero()) {
            rhs = Type::Union(rhs, (*(*this).cache_).kSingletonZero, Self::zone(this));
        }
        // Rule out NaN and -0, and check what we can do with the remaining type info.
        let mut type_ = Type::None_();
        lhs = Type::Intersect(lhs, Type::PlainNumber(), Self::zone(this));
        rhs = Type::Intersect(rhs, Type::PlainNumber(), Self::zone(this));
        // We can only derive a meaningful type if both {lhs} and {rhs} are inhabited,
        // and the {rhs} is not 0, otherwise the result is NaN independent of {lhs}.
        if !lhs.IsNone() && !Type::Is(&raw const rhs, (*(*this).cache_).kSingletonZero) {
            // Determine the bounds of {lhs} and {rhs}.
            let lmin = Type::Min(&raw const lhs);
            let lmax = Type::Max(&raw const lhs);
            let rmin = Type::Min(&raw const rhs);
            let rmax = Type::Max(&raw const rhs);
            // The sign of the result is the sign of the {lhs}.
            if lmin < 0.0 {
                maybe_minuszero = true;
            }
            // For integer inputs {lhs} and {rhs} we can infer a precise type.
            if Type::Is(&raw const lhs, (*(*this).cache_).kInteger)
                && Type::Is(&raw const rhs, (*(*this).cache_).kInteger)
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
                type_ = Type::Range_f64(min, max, Self::zone(this));
            } else {
                type_ = Type::PlainNumber();
            }
        }
        // Take into account the -0 and NaN information computed earlier.
        if maybe_minuszero {
            type_ = Type::Union(type_, Type::MinusZero(), Self::zone(this));
        }
        if maybe_nan {
            type_ = Type::Union(type_, Type::NaN(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn NumberBitwiseOr(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::NumberToInt32(this, lhs);
        rhs = Self::NumberToInt32(this, rhs);
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        let lmin = Type::Min(&raw const lhs);
        let rmin = Type::Min(&raw const rhs);
        let lmax = Type::Max(&raw const lhs);
        let rmax = Type::Max(&raw const rhs);
        // Or-ing any two values results in a value no smaller than their minimum.
        // Even no smaller than their maximum if both values are non-negative.
        let mut min: f64 = if lmin >= 0.0 && rmin >= 0.0 { rt::max(lmin, rmin) } else { rt::min(lmin, rmin) };
        let mut max = kMaxInt as f64;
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
        Type::Range_f64(min, max, Self::zone(this))
    }

    pub unsafe fn NumberBitwiseAnd(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::NumberToInt32(this, lhs);
        rhs = Self::NumberToInt32(this, rhs);
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        let lmin = Type::Min(&raw const lhs);
        let rmin = Type::Min(&raw const rhs);
        let lmax = Type::Max(&raw const lhs);
        let rmax = Type::Max(&raw const rhs);
        let mut min = kMinInt as f64;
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
        Type::Range_f64(min, max, Self::zone(this))
    }

    pub unsafe fn NumberBitwiseXor(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::NumberToInt32(this, lhs);
        rhs = Self::NumberToInt32(this, rhs);
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        let lmin = Type::Min(&raw const lhs);
        let rmin = Type::Min(&raw const rhs);
        let lmax = Type::Max(&raw const lhs);
        let rmax = Type::Max(&raw const rhs);
        if (lmin >= 0.0 && rmin >= 0.0) || (lmax < 0.0 && rmax < 0.0) {
            // Xor-ing negative or non-negative values results in a non-negative value.
            return Type::Unsigned31();
        }
        if (lmax < 0.0 && rmin >= 0.0) || (lmin >= 0.0 && rmax < 0.0) {
            // Xor-ing a negative and a non-negative value results in a negative value.
            // TODO(jarin) Use a range here.
            return Type::Negative32();
        }
        Type::Signed32()
    }

    pub unsafe fn NumberShiftLeft(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::NumberToInt32(this, lhs);
        rhs = Self::NumberToUint32(this, rhs);
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        let min_lhs: i32 = rt::f64_to_i32(Type::Min(&raw const lhs));
        let max_lhs: i32 = rt::f64_to_i32(Type::Max(&raw const lhs));
        let mut min_rhs: u32 = rt::f64_to_u32(Type::Min(&raw const rhs));
        let mut max_rhs: u32 = rt::f64_to_u32(Type::Max(&raw const rhs));
        if max_rhs > 31 {
            // rhs can be larger than the bitmask
            max_rhs = 31;
            min_rhs = 0;
        }
        if max_lhs > kMaxInt.wrapping_shr(max_rhs) || min_lhs < kMinInt.wrapping_shr(max_rhs) {
            // overflow possible
            return Type::Signed32();
        }
        let min =
            ((min_lhs as u32).wrapping_shl(min_rhs) as i32).min((min_lhs as u32).wrapping_shl(max_rhs) as i32) as f64;
        let max =
            ((max_lhs as u32).wrapping_shl(min_rhs) as i32).max((max_lhs as u32).wrapping_shl(max_rhs) as i32) as f64;
        if max == kMaxInt as f64 && min == kMinInt as f64 {
            return Type::Signed32();
        }
        Type::Range_f64(min, max, Self::zone(this))
    }

    pub unsafe fn NumberShiftRight(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::NumberToInt32(this, lhs);
        rhs = Self::NumberToUint32(this, rhs);
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        let min_lhs: i32 = rt::f64_to_i32(Type::Min(&raw const lhs));
        let max_lhs: i32 = rt::f64_to_i32(Type::Max(&raw const lhs));
        let mut min_rhs: u32 = rt::f64_to_u32(Type::Min(&raw const rhs));
        let mut max_rhs: u32 = rt::f64_to_u32(Type::Max(&raw const rhs));
        if max_rhs > 31 {
            // rhs can be larger than the bitmask
            max_rhs = 31;
            min_rhs = 0;
        }
        let min = min_lhs.wrapping_shr(min_rhs).min(min_lhs.wrapping_shr(max_rhs)) as f64;
        let max = max_lhs.wrapping_shr(min_rhs).max(max_lhs.wrapping_shr(max_rhs)) as f64;
        if max == kMaxInt as f64 && min == kMinInt as f64 {
            return Type::Signed32();
        }
        Type::Range_f64(min, max, Self::zone(this))
    }

    pub unsafe fn NumberShiftRightLogical(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::NumberToUint32(this, lhs);
        rhs = Self::NumberToUint32(this, rhs);
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        let min_lhs: u32 = rt::f64_to_u32(Type::Min(&raw const lhs));
        let max_lhs: u32 = rt::f64_to_u32(Type::Max(&raw const lhs));
        let mut min_rhs: u32 = rt::f64_to_u32(Type::Min(&raw const rhs));
        let mut max_rhs: u32 = rt::f64_to_u32(Type::Max(&raw const rhs));
        if max_rhs > 31 {
            // rhs can be larger than the bitmask
            max_rhs = 31;
            min_rhs = 0;
        }
        let min = min_lhs.wrapping_shr(max_rhs) as f64;
        let max = max_lhs.wrapping_shr(min_rhs) as f64;
        if min == 0.0 && max == kMaxInt as f64 {
            return Type::Unsigned31();
        }
        if min == 0.0 && max == kMaxUInt32 as f64 {
            return Type::Unsigned32();
        }
        Type::Range_f64(min, max, Self::zone(this))
    }

    pub unsafe fn NumberAtan2(this: *mut Self, lhs: Type, rhs: Type) -> Type { Type::Number() }

    pub unsafe fn NumberImul(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        // TODO(turbofan): We should be able to do better here.
        Type::Signed32()
    }

    pub unsafe fn NumberMax(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        if Type::Is(&raw const lhs, Type::NaN()) || Type::Is(&raw const rhs, Type::NaN()) {
            return Type::NaN();
        }
        let mut type_ = Type::None_();
        if Type::Maybe(&raw const lhs, Type::NaN()) || Type::Maybe(&raw const rhs, Type::NaN()) {
            type_ = Type::Union(type_, Type::NaN(), Self::zone(this));
        }
        if Type::Maybe(&raw const lhs, Type::MinusZero()) || Type::Maybe(&raw const rhs, Type::MinusZero()) {
            type_ = Type::Union(type_, Type::MinusZero(), Self::zone(this));
            // In order to ensure monotonicity of the computation below, we additionally
            // pretend +0 is present (for simplicity on both sides).
            lhs = Type::Union(lhs, (*(*this).cache_).kSingletonZero, Self::zone(this));
            rhs = Type::Union(rhs, (*(*this).cache_).kSingletonZero, Self::zone(this));
        }
        if !Type::Is(&raw const lhs, (*(*this).cache_).kIntegerOrMinusZeroOrNaN)
            || !Type::Is(&raw const rhs, (*(*this).cache_).kIntegerOrMinusZeroOrNaN)
        {
            return Type::Union(type_, Type::Union(lhs, rhs, Self::zone(this)), Self::zone(this));
        }
        lhs = Type::Intersect(lhs, (*(*this).cache_).kInteger, Self::zone(this));
        rhs = Type::Intersect(rhs, (*(*this).cache_).kInteger, Self::zone(this));
        let min: f64 = rt::max(Type::Min(&raw const lhs), Type::Min(&raw const rhs));
        let max: f64 = rt::max(Type::Max(&raw const lhs), Type::Max(&raw const rhs));
        type_ = Type::Union(type_, Type::Range_f64(min, max, Self::zone(this)), Self::zone(this));
        type_
    }

    pub unsafe fn NumberMin(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        if Type::Is(&raw const lhs, Type::NaN()) || Type::Is(&raw const rhs, Type::NaN()) {
            return Type::NaN();
        }
        let mut type_ = Type::None_();
        if Type::Maybe(&raw const lhs, Type::NaN()) || Type::Maybe(&raw const rhs, Type::NaN()) {
            type_ = Type::Union(type_, Type::NaN(), Self::zone(this));
        }
        if Type::Maybe(&raw const lhs, Type::MinusZero()) || Type::Maybe(&raw const rhs, Type::MinusZero()) {
            type_ = Type::Union(type_, Type::MinusZero(), Self::zone(this));
            // In order to ensure monotonicity of the computation below, we additionally
            // pretend +0 is present (for simplicity on both sides).
            lhs = Type::Union(lhs, (*(*this).cache_).kSingletonZero, Self::zone(this));
            rhs = Type::Union(rhs, (*(*this).cache_).kSingletonZero, Self::zone(this));
        }
        if !Type::Is(&raw const lhs, (*(*this).cache_).kIntegerOrMinusZeroOrNaN)
            || !Type::Is(&raw const rhs, (*(*this).cache_).kIntegerOrMinusZeroOrNaN)
        {
            return Type::Union(type_, Type::Union(lhs, rhs, Self::zone(this)), Self::zone(this));
        }
        lhs = Type::Intersect(lhs, (*(*this).cache_).kInteger, Self::zone(this));
        rhs = Type::Intersect(rhs, (*(*this).cache_).kInteger, Self::zone(this));
        let min: f64 = rt::min(Type::Min(&raw const lhs), Type::Min(&raw const rhs));
        let max: f64 = rt::min(Type::Max(&raw const lhs), Type::Max(&raw const rhs));
        type_ = Type::Union(type_, Type::Range_f64(min, max, Self::zone(this)), Self::zone(this));
        type_
    }

    pub unsafe fn NumberPow(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        // TODO(turbofan): We should be able to do better here.
        Type::Number()
    }

    pub unsafe fn SpeculativeNumberAdd(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::SpeculativeToNumber(this, lhs);
        rhs = Self::SpeculativeToNumber(this, rhs);
        Self::NumberAdd(this, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberSubtract(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::SpeculativeToNumber(this, lhs);
        rhs = Self::SpeculativeToNumber(this, rhs);
        Self::NumberSubtract(this, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberMultiply(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::SpeculativeToNumber(this, lhs);
        rhs = Self::SpeculativeToNumber(this, rhs);
        Self::NumberMultiply(this, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberPow(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::SpeculativeToNumber(this, lhs);
        rhs = Self::SpeculativeToNumber(this, rhs);
        Self::NumberPow(this, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberDivide(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::SpeculativeToNumber(this, lhs);
        rhs = Self::SpeculativeToNumber(this, rhs);
        Self::NumberDivide(this, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberModulus(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::SpeculativeToNumber(this, lhs);
        rhs = Self::SpeculativeToNumber(this, rhs);
        Self::NumberModulus(this, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberBitwiseOr(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::SpeculativeToNumber(this, lhs);
        rhs = Self::SpeculativeToNumber(this, rhs);
        Self::NumberBitwiseOr(this, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberBitwiseAnd(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::SpeculativeToNumber(this, lhs);
        rhs = Self::SpeculativeToNumber(this, rhs);
        Self::NumberBitwiseAnd(this, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberBitwiseXor(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::SpeculativeToNumber(this, lhs);
        rhs = Self::SpeculativeToNumber(this, rhs);
        Self::NumberBitwiseXor(this, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberShiftLeft(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::SpeculativeToNumber(this, lhs);
        rhs = Self::SpeculativeToNumber(this, rhs);
        Self::NumberShiftLeft(this, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberShiftRight(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::SpeculativeToNumber(this, lhs);
        rhs = Self::SpeculativeToNumber(this, rhs);
        Self::NumberShiftRight(this, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberShiftRightLogical(this: *mut Self, mut lhs: Type, mut rhs: Type) -> Type {
        lhs = Self::SpeculativeToNumber(this, lhs);
        rhs = Self::SpeculativeToNumber(this, rhs);
        Self::NumberShiftRightLogical(this, lhs, rhs)
    }

    pub unsafe fn Int32Add(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Int32LessThanOrEqual(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Int32Sub(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Int64Add(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Int64Sub(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Load(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Uint32Div(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Uint32LessThan(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Uint32LessThanOrEqual(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Uint64Div(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Uint64LessThan(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Uint64LessThanOrEqual(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Word32And(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Word32Equal(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Word32Or(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Word32Shl(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Word32Shr(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Word64And(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Word64Shl(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn Word64Shr(this: *mut Self, p1: Type, p2: Type) -> Type { Type::Machine() }

    pub unsafe fn ChangeUint32ToUint64(this: *mut Self, input: Type) -> Type { Type::Machine() }

    pub unsafe fn BigIntAdd(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn BigIntBitwiseAnd(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn BigIntBitwiseOr(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn BigIntBitwiseXor(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn BigIntDivide(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn BigIntModulus(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn BigIntMultiply(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn BigIntShiftLeft(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn BigIntShiftRight(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn BigIntSubtract(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn BigIntNegate(this: *mut Self, type_: Type) -> Type {
        if type_.IsNone() {
            return type_;
        }
        Type::BigInt()
    }

    pub unsafe fn SpeculativeBigIntAdd(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn SpeculativeBigIntBitwiseAnd(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn SpeculativeBigIntBitwiseOr(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn SpeculativeBigIntBitwiseXor(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn SpeculativeBigIntDivide(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn SpeculativeBigIntModulus(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn SpeculativeBigIntMultiply(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn SpeculativeBigIntShiftLeft(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn SpeculativeBigIntShiftRight(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn SpeculativeBigIntSubtract(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::BigInt()
    }

    pub unsafe fn SpeculativeBigIntNegate(this: *mut Self, type_: Type) -> Type {
        if type_.IsNone() {
            return type_;
        }
        Type::BigInt()
    }

    pub unsafe fn SpeculativeToBigInt(this: *mut Self, type_: Type) -> Type {
        Self::ToBigInt(this, Type::Intersect(type_, Type::BigInt(), Self::zone(this)))
    }

    pub unsafe fn SpeculativeToNumber(this: *mut Self, type_: Type) -> Type {
        Self::ToNumber(this, Type::Intersect(type_, Type::NumberOrOddball(), Self::zone(this)))
    }

    pub unsafe fn ToPrimitive(this: *mut Self, type_: Type) -> Type {
        if Type::Is(&raw const type_, Type::Primitive()) {
            return type_;
        }
        Type::Primitive()
    }

    pub unsafe fn Invert(this: *mut Self, type_: Type) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Self::singleton_false(this)) {
            return Self::singleton_true(this);
        }
        if Type::Is(&raw const type_, Self::singleton_true(this)) {
            return Self::singleton_false(this);
        }
        type_
    }

    pub unsafe fn Invert_Flags_ComparisonOutcomeFlags_u32(this: *mut Self, outcome: Flags<u32>) -> Flags<u32> {
        let mut result = <Flags<u32>>::base_new_T_8f479(0);
        if base_op_and_T_T_26ac5(outcome, Self::kComparisonUndefined).to_u32() != 0 {
            <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut result, Self::kComparisonUndefined);
        }
        if base_op_and_T_T_26ac5(outcome, Self::kComparisonTrue).to_u32() != 0 {
            <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut result, Self::kComparisonFalse);
        }
        if base_op_and_T_T_26ac5(outcome, Self::kComparisonFalse).to_u32() != 0 {
            <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut result, Self::kComparisonTrue);
        }
        result
    }

    pub unsafe fn FalsifyUndefined(this: *mut Self, outcome: Flags<u32>) -> Type {
        if base_op_and_T_T_26ac5(outcome, Self::kComparisonFalse).to_u32() != 0
            || base_op_and_T_T_26ac5(outcome, Self::kComparisonUndefined).to_u32() != 0
        {
            return if base_op_and_T_T_26ac5(outcome, Self::kComparisonTrue).to_u32() != 0 {
                Type::Boolean()
            } else {
                Self::singleton_false(this)
            };
        }
        // Type should be non empty, so we know it should be true.
        Self::singleton_true(this)
    }
}

pub unsafe fn JSType(type_: Type) -> Type {
    if Type::Is(&raw const type_, Type::Boolean()) {
        return Type::Boolean();
    }
    if Type::Is(&raw const type_, Type::String_()) {
        return Type::String_();
    }
    if Type::Is(&raw const type_, Type::Number()) {
        return Type::Number();
    }
    if Type::Is(&raw const type_, Type::BigInt()) {
        return Type::BigInt();
    }
    if Type::Is(&raw const type_, Type::Undefined()) {
        return Type::Undefined();
    }
    if Type::Is(&raw const type_, Type::Null()) {
        return Type::Null();
    }
    if Type::Is(&raw const type_, Type::Symbol()) {
        return Type::Symbol();
    }
    if Type::Is(&raw const type_, Type::Receiver()) {
        // JS "Object"
        return Type::Receiver();
    }
    Type::Any()
}

impl OperationTyper {
    /// Comparison operators.
    pub unsafe fn SameValue(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        if !Type::Maybe(&JSType(lhs), JSType(rhs)) {
            return Self::singleton_false(this);
        }
        if Type::Is(&raw const lhs, Type::NaN()) {
            if Type::Is(&raw const rhs, Type::NaN()) {
                return Self::singleton_true(this);
            }
            if !Type::Maybe(&raw const rhs, Type::NaN()) {
                return Self::singleton_false(this);
            }
        } else if Type::Is(&raw const rhs, Type::NaN()) {
            if !Type::Maybe(&raw const lhs, Type::NaN()) {
                return Self::singleton_false(this);
            }
        }
        if Type::Is(&raw const lhs, Type::MinusZero()) {
            if Type::Is(&raw const rhs, Type::MinusZero()) {
                return Self::singleton_true(this);
            }
            if !Type::Maybe(&raw const rhs, Type::MinusZero()) {
                return Self::singleton_false(this);
            }
        } else if Type::Is(&raw const rhs, Type::MinusZero()) {
            if !Type::Maybe(&raw const lhs, Type::MinusZero()) {
                return Self::singleton_false(this);
            }
        }
        if Type::Is(&raw const lhs, Type::OrderedNumber())
            && Type::Is(&raw const rhs, Type::OrderedNumber())
            && (Type::Max(&raw const lhs) < Type::Min(&raw const rhs)
                || Type::Min(&raw const lhs) > Type::Max(&raw const rhs))
        {
            return Self::singleton_false(this);
        }
        Type::Boolean()
    }

    pub unsafe fn SameValueNumbersOnly(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        // SameValue and SamevalueNumbersOnly only differ in treatment of
        // strings and biginits. Since the SameValue typer does not do anything
        // special about strings or bigints, we can just use it here.
        Self::SameValue(this, lhs, rhs)
    }

    pub unsafe fn StrictEqual(this: *mut Self, lhs: Type, rhs: Type) -> Type {
        rt::check!(!lhs.IsNone(), V8_Fatal, c"!lhs.IsNone()");
        rt::check!(!rhs.IsNone(), V8_Fatal, c"!rhs.IsNone()");
        if !Type::Maybe(&JSType(lhs), JSType(rhs)) {
            return Self::singleton_false(this);
        }
        if Type::Is(&raw const lhs, Type::NaN()) || Type::Is(&raw const rhs, Type::NaN()) {
            return Self::singleton_false(this);
        }
        if Type::Is(&raw const lhs, Type::Number())
            && Type::Is(&raw const rhs, Type::Number())
            && (Type::Max(&raw const lhs) < Type::Min(&raw const rhs)
                || Type::Min(&raw const lhs) > Type::Max(&raw const rhs))
        {
            return Self::singleton_false(this);
        }
        if Type::IsSingleton(&raw const lhs) && Type::Is(&raw const rhs, lhs) {
            // Types are equal and are inhabited only by a single semantic value,
            // which is not nan due to the earlier check.
            return Self::singleton_true(this);
        }
        if (Type::Is(&raw const lhs, Type::Unique()) || Type::Is(&raw const rhs, Type::Unique()))
            && !Type::Maybe(&raw const lhs, rhs)
        {
            // One of the inputs has a canonical representation but types don't overlap.
            return Self::singleton_false(this);
        }
        Type::Boolean()
    }

    /// Check operators.
    pub unsafe fn CheckBounds(this: *mut Self, mut index: Type, length: Type) -> Type {
        if Type::Is(&raw const length, (*(*this).cache_).kSingletonZero) {
            return Type::None_();
        }
        let upper_bound = Type::Range_f64(0.0, Type::Max(&raw const length) - 1.0, Self::zone(this));
        if Type::Maybe(&raw const index, Type::String_()) {
            return upper_bound;
        }
        if Type::Maybe(&raw const index, Type::MinusZero()) {
            index = Type::Union(index, (*(*this).cache_).kSingletonZero, Self::zone(this));
        }
        Type::Intersect(index, upper_bound, Self::zone(this))
    }

    pub unsafe fn CheckFloat64Hole(this: *mut Self, mut type_: Type) -> Type {
        if Type::Maybe(&raw const type_, Type::Hole()) {
            // Turn a "hole" into undefined.

            type_ = Type::Intersect(type_, Type::NumberOrUndefined(), Self::zone(this));
            type_ = Type::Union(type_, Type::Undefined(), Self::zone(this));
        }
        type_
    }

    pub unsafe fn CheckNumber(this: *mut Self, type_: Type) -> Type {
        Type::Intersect(type_, Type::Number(), Self::zone(this))
    }

    pub unsafe fn CheckNumberOrUndefined(this: *mut Self, type_: Type) -> Type {
        Type::Intersect(type_, Type::NumberOrUndefined(), Self::zone(this))
    }

    pub unsafe fn CheckNumberFitsInt32(this: *mut Self, type_: Type) -> Type {
        Type::Intersect(type_, Type::Signed32(), Self::zone(this))
    }

    pub unsafe fn TypeTypeGuard(this: *mut Self, sigma_op: *const Operator, input: Type) -> Type {
        Type::Intersect(input, TypeGuardTypeOf(sigma_op), Self::zone(this))
    }

    pub unsafe fn ConvertTaggedHoleToUndefined(this: *mut Self, input: Type) -> Type {
        if Type::Maybe(&raw const input, Type::Hole()) {
            // Turn a "hole" into undefined.
            let type_ = Type::Intersect(input, Type::NonInternal(), Self::zone(this));
            return Type::Union(type_, Type::Undefined(), Self::zone(this));
        }
        input
    }

    pub unsafe fn ToBoolean(this: *mut Self, type_: Type) -> Type {
        if Type::Is(&raw const type_, Type::Boolean()) {
            return type_;
        }
        if Type::Is(&raw const type_, (*this).falsish_) {
            return (*this).singleton_false_;
        }
        if Type::Is(&raw const type_, (*this).truish_) {
            return (*this).singleton_true_;
        }
        if Type::Is(&raw const type_, Type::Number()) {
            return Self::NumberToBoolean(this, type_);
        }
        Type::Boolean()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationTyper {
    pub zone_: *mut Zone,
    pub cache_: *const TypeCache,
    pub infinity_: Type,
    pub minus_infinity_: Type,
    pub singleton_NaN_string_: Type,
    pub singleton_zero_string_: Type,
    pub singleton_false_: Type,
    pub singleton_true_: Type,
    pub signed32ish_: Type,
    pub unsigned32ish_: Type,
    pub singleton_empty_string_: Type,
    pub truish_: Type,
    pub falsish_: Type,
}

pub type OperationTyper_ComparisonOutcomeFlags = u32;
impl OperationTyper {
    pub const kComparisonTrue: OperationTyper_ComparisonOutcomeFlags = 1;
    pub const kComparisonFalse: OperationTyper_ComparisonOutcomeFlags = 2;
    pub const kComparisonUndefined: OperationTyper_ComparisonOutcomeFlags = 4;

    #[inline]
    pub unsafe fn singleton_false(this: *const Self) -> Type { (*this).singleton_false_ }

    #[inline]
    pub unsafe fn singleton_true(this: *const Self) -> Type { (*this).singleton_true_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}
