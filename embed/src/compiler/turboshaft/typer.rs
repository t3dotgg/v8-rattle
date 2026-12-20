// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typer.cc, src/compiler/turboshaft/typer.h
// What libv8.so has in another form than src/compiler/turboshaft/typer.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func, function_13_2, function_14_2};

impl FloatOperationTyper<32> {
    /// Tries to construct the product of two sets where values are generated using
    /// {combine}. Returns Type::invalid() if a set cannot be constructed (e.g.
    /// because the result exceeds the maximal number of set elements).
    #[inline]
    pub unsafe fn product_set(
        l: *const Float32Type,
        r: *const Float32Type,
        mut special_values: u32,
        zone: *mut Zone,
        combine: *mut function_14_2,
    ) -> Type {
        rt::scoped!(vector<f32, allocator<f32>>, results = vector::<f32, allocator<f32>>::new());
        let combine_with_left = {
            let results = &raw mut results;
            move |left: f32| {
                let mut j: i32 = 0;
                while j < Float32Type::set_size(r) {
                    vector::push_back(results, function_14_2::call_2(combine, left, Float32Type::set_element(r, j)));
                    j += 1;
                }
                if Float32Type::has_minus_zero(r) {
                    vector::push_back(results, function_14_2::call_2(combine, left, -0.0f64 as f32));
                }
                if Float32Type::has_nan(r) {
                    vector::push_back(results, function_14_2::call_2(combine, left, NAN_V_32));
                }
            }
        };
        let mut i: i32 = 0;
        while i < Float32Type::set_size(l) {
            combine_with_left(Float32Type::set_element(l, i));
            i += 1;
        }
        if Float32Type::has_minus_zero(l) {
            combine_with_left(-0.0f64 as f32);
        }
        if Float32Type::has_nan(l) {
            combine_with_left(NAN_V_32);
        }
        if erase_if(&raw mut results, |v: f32| isnan(v)) > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        if erase_if(&raw mut results, |v: f32| is_minus_zero(v as f64)) > 0 {
            special_values |= FloatTypeSpecial::MinusZero as u32;
        }
        sort(&raw mut results);
        let it = unique(vector::begin_mut(&raw mut results), vector::end_mut(&raw mut results));
        if distance_2(vector::begin_mut(&raw mut results), it) > Self::SET_THRESHOLD as isize {
            return Type::invalid();
        }
        vector::erase_wrap_iter(
            &raw mut results,
            __wrap_iter::from_ptr(it),
            __wrap_iter::from_ptr(vector::end_mut(&raw mut results)),
        );
        if vector::empty(&raw const results) {
            return Float32Type::only_special_values::<{ Float32Type::KIND as u8 }>(special_values).base;
        }
        Self::set(&mut rt::scoped(vector::new_move(&raw mut results)).0, special_values, zone).base
    }

    #[inline]
    pub unsafe fn add(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float32Type::has_nan(&raw const l) || Float32Type::has_nan(&raw const r);
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero = true;
        if Float32Type::has_minus_zero(&raw const l) {
            l = Float32Type::least_upper_bound(&raw const l, &Float32Type::constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        if Float32Type::has_minus_zero(&raw const r) {
            r = Float32Type::least_upper_bound(&raw const r, &Float32Type::constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = AddClosure::<32> { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_14_2);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_14_2::construct(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float32Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float32Type::minmax(&raw const r);
        let mut results = rt::room!(array<f32, 4>);
        *array::index_mut(&raw mut results, 0) = l_min + r_min;
        *array::index_mut(&raw mut results, 1) = l_min + r_max;
        *array::index_mut(&raw mut results, 2) = l_max + r_min;
        *array::index_mut(&raw mut results, 3) = l_max + r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan(*array::index_mut(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return Float32Type::only_special_values::<{ Float32Type::KIND as u8 }>(special_values).base;
            }
        }
        let result_min = array_min_f32(&raw const results);
        let result_max = array_max_f32(&raw const results);
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn subtract(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float32Type::has_nan(&raw const l) || Float32Type::has_nan(&raw const r);
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero = false;
        if Float32Type::has_minus_zero(&raw const l) {
            l = Float32Type::least_upper_bound(&raw const l, &Float32Type::constant(0.0), zone);
            maybe_minuszero = Float32Type::contains(&raw const r, 0.0);
        }
        if Float32Type::has_minus_zero(&raw const r) {
            r = Float32Type::least_upper_bound(&raw const r, &Float32Type::constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = SubtractClosure::<32> { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_14_2);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_14_2::construct(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float32Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float32Type::minmax(&raw const r);
        let mut results = rt::room!(array<f32, 4>);
        *array::index_mut(&raw mut results, 0) = l_min - r_min;
        *array::index_mut(&raw mut results, 1) = l_min - r_max;
        *array::index_mut(&raw mut results, 2) = l_max - r_min;
        *array::index_mut(&raw mut results, 3) = l_max - r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan(*array::index_mut(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
            }
        }
        let result_min = array_min_f32(&raw const results);
        let result_max = array_max_f32(&raw const results);
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn multiply(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float32Type::has_nan(&raw const l)
            || Float32Type::has_nan(&raw const r)
            || (Self::is_zeroish(&raw const l)
                && (Float32Type::min(&raw const r) == -Self::INF || Float32Type::max(&raw const r) == Self::INF))
            || (Self::is_zeroish(&raw const r)
                && (Float32Type::min(&raw const l) == -Self::INF || Float32Type::max(&raw const r) == Self::INF));
        // Try to rule out -0.
        let maybe_minuszero = Float32Type::has_minus_zero(&raw const l)
            || Float32Type::has_minus_zero(&raw const r)
            || (Self::is_zeroish(&raw const l) && (Float32Type::min(&raw const r) as f64) < 0.0)
            || (Self::is_zeroish(&raw const r) && (Float32Type::min(&raw const l) as f64) < 0.0);
        if Float32Type::has_minus_zero(&raw const l) {
            l = Float32Type::least_upper_bound(&raw const l, &Float32Type::constant(0.0), zone);
        }
        if Float32Type::has_minus_zero(&raw const r) {
            r = Float32Type::least_upper_bound(&raw const r, &Float32Type::constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MultiplyClosure::<32> { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_14_2);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_14_2::construct(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float32Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float32Type::minmax(&raw const r);
        let mut results = rt::room!(array<f32, 4>);
        *array::index_mut(&raw mut results, 0) = l_min * r_min;
        *array::index_mut(&raw mut results, 1) = l_min * r_max;
        *array::index_mut(&raw mut results, 2) = l_max * r_min;
        *array::index_mut(&raw mut results, 3) = l_max * r_max;
        for i in 0..4i32 {
            if isnan(*array::index_mut(&raw mut results, i as usize)) {
                return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
            }
        }
        let mut result_min = array_min_f32(&raw const results);
        let mut result_max = array_max_f32(&raw const results);
        if result_min as f64 <= 0.0 && 0.0 <= result_max as f64 && ((l_min as f64) < 0.0 || (r_min as f64) < 0.0) {
            special_values |= FloatTypeSpecial::MinusZero as u32;
            // Remove -0.
            result_min = (result_min as f64 + 0.0) as f32;
            result_max = (result_max as f64 + 0.0) as f32;
        }
        // 0 * V8_INFINITY is NaN, regardless of sign
        if ((l_min == -Self::INF || l_max == Self::INF) && (r_min as f64 <= 0.0 && 0.0 <= r_max as f64))
            || ((r_min == -Self::INF || r_max == Self::INF) && (l_min as f64 <= 0.0 && 0.0 <= l_max as f64))
        {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        let type_ = Self::range(result_min, result_max, special_values, zone);
        type_.base
    }

    #[inline]
    pub unsafe fn divide(l: *const Float32Type, r: *const Float32Type, zone: *mut Zone) -> Type {
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        if Float32Type::is_only_nan(l) || Float32Type::is_only_nan(r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        // If both sides are decently small sets, we produce the product set.
        let combine = DivideClosure::<32> { _empty: 0 };
        if Float32Type::is_set(l) && Float32Type::is_set(r) {
            let result: Type = {
                rt::temp!(t, function_14_2);
                function_14_2::construct(t.p(), combine);
                Self::product_set(l, r, 0, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        let pair { first: l_min, second: l_max } = Float32Type::minmax(l);
        let pair { first: r_min, second: r_max } = Float32Type::minmax(r);
        let maybe_nan = Float32Type::has_nan(l)
            || Self::is_zeroish(r)
            || ((l_min == -Self::INF || l_max == Self::INF) && (r_min == -Self::INF || r_max == Self::INF));
        // Try to rule out -0.
        // -0 / r (r > 0)
        // 0 / r (r < 0)
        let mut maybe_minuszero =
            (Float32Type::has_minus_zero(l) && r_max > 0.0) || (Float32Type::contains(l, 0.0) && r_min < 0.0);
        // if l can be negative and r can be positive, check if it can happen that
        // the division can produce a minus zero. by dividing a small negative
        // number by a large positive number.
        if !maybe_minuszero && l_min < 0.0 && r_max > 0.0 {
            let closest_neg: f32 = if l_max < 0.0 { l_max } else { -1e-45 };
            maybe_minuszero = is_minus_zero_f32(closest_neg / r_max);
        }
        // Repeat the same for a small positive number and a large negative number.
        if !maybe_minuszero && l_max > 0.0 && r_min < 0.0 {
            let closest_pos: f32 = if l_min > 0.0 { l_min } else { 1e-45 };
            maybe_minuszero = is_minus_zero_f32(closest_pos / r_min);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        let r_all_positive = r_min >= 0.0 && !Float32Type::has_minus_zero(r);
        let r_all_negative = r_max < 0.0;
        // If r doesn't span 0, we can try to compute a more precise type.
        if r_all_positive || r_all_negative {
            // If r does not contain 0 or -0, we can compute a range.
            if r_min > 0.0 && !Float32Type::has_minus_zero(r) {
                let mut results = rt::room!(array<f32, 4>);
                *array::index_mut(&raw mut results, 0) = l_min / r_min;
                *array::index_mut(&raw mut results, 1) = l_min / r_max;
                *array::index_mut(&raw mut results, 2) = l_max / r_min;
                *array::index_mut(&raw mut results, 3) = l_max / r_max;
                for res in rt::values(array::begin_mut(&raw mut results).__i, array::end_mut(&raw mut results).__i) {
                    if isnan(res) {
                        return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32)
                            .base;
                    }
                }
                let result_min = array_min_f32(&raw const results);
                let result_max = array_max_f32(&raw const results);
                return Self::range(result_min, result_max, special_values, zone).base;
            }
            // Otherwise we try to check for the sign of the result.
            if l_max < 0.0 {
                if r_all_positive {
                    // All values are negative.
                    return Self::range(-Self::INF, next_smaller_f32(0.0), special_values, zone).base;
                } else {
                    // All values are positive.
                    return Self::range(0.0, Self::INF, special_values, zone).base;
                }
            } else if l_min >= 0.0 && !Float32Type::has_minus_zero(l) {
                if r_all_positive {
                    // All values are positive.
                    return Self::range(0.0, Self::INF, special_values, zone).base;
                } else {
                    // All values are negative.
                    return Self::range(-Self::INF, next_smaller_f32(0.0), special_values, zone).base;
                }
            }
        }
        // Otherwise we give up on a precise type.
        Float32Type::any(special_values).base
    }

    #[inline]
    pub unsafe fn min(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float32Type::has_nan(&raw const l) || Float32Type::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if Float32Type::has_minus_zero(&raw const l) && !((Float32Type::max(&raw const r) as f64) < 0.0) {
            maybe_minuszero = true;
            l = Float32Type::least_upper_bound(&raw const l, &Float32Type::constant(0.0), zone);
        }
        if Float32Type::has_minus_zero(&raw const r) && !((Float32Type::max(&raw const l) as f64) < 0.0) {
            maybe_minuszero = true;
            r = Float32Type::least_upper_bound(&raw const r, &Float32Type::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MinClosure::<32> { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t, function_14_2);
                function_14_2::construct(t.p(), combine);
                Self::product_set(&raw const l, &raw const r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float32Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float32Type::minmax(&raw const r);
        let min: f32 = rt::min(l_min, r_min);
        let max: f32 = rt::min(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn max(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float32Type::has_nan(&raw const l) || Float32Type::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if Float32Type::has_minus_zero(&raw const l) && !(Float32Type::min(&raw const r) as f64 > 0.0) {
            maybe_minuszero = true;
            l = Float32Type::least_upper_bound(&raw const l, &Float32Type::constant(0.0), zone);
        }
        if Float32Type::has_minus_zero(&raw const r) && !(Float32Type::min(&raw const l) as f64 > 0.0) {
            maybe_minuszero = true;
            r = Float32Type::least_upper_bound(&raw const r, &Float32Type::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MaxClosure::<32> { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t, function_14_2);
                function_14_2::construct(t.p(), combine);
                Self::product_set(&raw const l, &raw const r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float32Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float32Type::minmax(&raw const r);
        let min: f32 = rt::max(l_min, r_min);
        let max: f32 = rt::max(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn power(l: *const Float32Type, r: *const Float32Type, zone: *mut Zone) -> Type {
        // x ** NaN => Nan.
        if Float32Type::is_only_nan(r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        // x ** +-0 => 1.
        if Float32Type::is_constant_with_value(r, 0.0) || Float32Type::is_only_minus_zero(r) {
            return Float32Type::constant(1.0).base;
        }
        if Float32Type::is_only_nan(l) {
            // NaN ** 0 => 1.
            if Float32Type::contains(r, 0.0) || Float32Type::has_minus_zero(r) {
                return Float32Type::set_initializer_list(
                    initializer_list::<f32>::of(&[1.0]),
                    FloatTypeSpecial::NaN as u32,
                    zone,
                )
                .base;
            }
            // NaN ** x => NaN (x != +-0).
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let mut maybe_nan = Float32Type::has_nan(l) || Float32Type::has_nan(r);
        // +-1 ** +-Infinity => NaN.
        if Float32Type::contains(r, -Self::INF) || Float32Type::contains(r, Self::INF) {
            if Float32Type::contains(l, 1.0) || Float32Type::contains(l, -1.0) {
                maybe_nan = true;
            }
        }
        // a ** b produces NaN if a < 0 && b is fraction.
        if (Float32Type::min(l) as f64) < 0.0 && !Self::is_integer_set(r) {
            maybe_nan = true;
        }
        // Precise checks for when the result can be -0 is difficult, because of
        // large (negative) exponents. To be safe we add -0 whenever the left hand
        // side can be negative. We might refine this when necessary.
        let maybe_minus_zero = (Float32Type::min(l) as f64) < 0.0 || Float32Type::has_minus_zero(l);
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minus_zero { FloatTypeSpecial::MinusZero as u32 } else { 0 }
            | Float32Type::special_values(l);
        // If both sides are decently small sets, we produce the product set.
        // Use the same pow implementation as the runtime and constant folding.
        let combine = PowerClosure::<32> { _empty: 0 };
        if Float32Type::is_set(l) && Float32Type::is_set(r) {
            let result: Type = {
                rt::temp!(t, function_14_2);
                function_14_2::construct(t.p(), combine);
                Self::product_set(l, r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        Float32Type::any(special_values).base
    }
}

impl FloatOperationTyper<64> {
    #[inline]
    pub unsafe fn product_set(
        l: *const Float64Type,
        r: *const Float64Type,
        mut special_values: u32,
        zone: *mut Zone,
        combine: *mut function_13_2,
    ) -> Type {
        rt::scoped!(vector<f64, allocator<f64>>, results = vector::<f64, allocator<f64>>::new());
        let combine_with_left = {
            let results = &raw mut results;
            move |left: f64| {
                let mut j: i32 = 0;
                while j < Float64Type::set_size(r) {
                    vector::push_back(results, function_13_2::call_2(combine, left, Float64Type::set_element(r, j)));
                    j += 1;
                }
                if Float64Type::has_minus_zero(r) {
                    vector::push_back(results, function_13_2::call_2(combine, left, -0.0));
                }
                if Float64Type::has_nan(r) {
                    vector::push_back(results, function_13_2::call_2(combine, left, NAN_V_64));
                }
            }
        };
        let mut i: i32 = 0;
        while i < Float64Type::set_size(l) {
            combine_with_left(Float64Type::set_element(l, i));
            i += 1;
        }
        if Float64Type::has_minus_zero(l) {
            combine_with_left(-0.0);
        }
        if Float64Type::has_nan(l) {
            combine_with_left(NAN_V_64);
        }
        if erase_if(&raw mut results, |v: f64| isnan_f64(v)) > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        if erase_if(&raw mut results, |v: f64| is_minus_zero(v)) > 0 {
            special_values |= FloatTypeSpecial::MinusZero as u32;
        }
        sort(&raw mut results);
        let it = unique(vector::begin_mut(&raw mut results), vector::end_mut(&raw mut results));
        if distance_2(vector::begin_mut(&raw mut results), it) > Self::SET_THRESHOLD as isize {
            return Type::invalid();
        }
        vector::erase_wrap_iter(
            &raw mut results,
            __wrap_iter::from_ptr(it),
            __wrap_iter::from_ptr(vector::end_mut(&raw mut results)),
        );
        if vector::empty(&raw const results) {
            return Float64Type::only_special_values::<{ Float64Type::KIND as u8 }>(special_values).base;
        }
        Self::set(&mut rt::scoped(vector::new_move(&raw mut results)).0, special_values, zone).base
    }

    #[inline]
    pub unsafe fn add(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float64Type::has_nan(&raw const l) || Float64Type::has_nan(&raw const r);
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero = true;
        if Float64Type::has_minus_zero(&raw const l) {
            l = Float64Type::least_upper_bound(&raw const l, &Float64Type::constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        if Float64Type::has_minus_zero(&raw const r) {
            r = Float64Type::least_upper_bound(&raw const r, &Float64Type::constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = AddClosure::<64> { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_13_2);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_13_2::construct(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float64Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float64Type::minmax(&raw const r);
        let mut results = rt::room!(array<f64, 4>);
        *array::index_mut(&raw mut results, 0) = l_min + r_min;
        *array::index_mut(&raw mut results, 1) = l_min + r_max;
        *array::index_mut(&raw mut results, 2) = l_max + r_min;
        *array::index_mut(&raw mut results, 3) = l_max + r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*array::index_mut(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return Float64Type::only_special_values::<{ Float64Type::KIND as u8 }>(special_values).base;
            }
        }
        let result_min = array_min_f64(&raw const results);
        let result_max = array_max_f64(&raw const results);
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn subtract(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float64Type::has_nan(&raw const l) || Float64Type::has_nan(&raw const r);
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero = false;
        if Float64Type::has_minus_zero(&raw const l) {
            l = Float64Type::least_upper_bound(&raw const l, &Float64Type::constant(0.0), zone);
            maybe_minuszero = Float64Type::contains(&raw const r, 0.0);
        }
        if Float64Type::has_minus_zero(&raw const r) {
            r = Float64Type::least_upper_bound(&raw const r, &Float64Type::constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = SubtractClosure::<64> { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_13_2);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_13_2::construct(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float64Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float64Type::minmax(&raw const r);
        let mut results = rt::room!(array<f64, 4>);
        *array::index_mut(&raw mut results, 0) = l_min - r_min;
        *array::index_mut(&raw mut results, 1) = l_min - r_max;
        *array::index_mut(&raw mut results, 2) = l_max - r_min;
        *array::index_mut(&raw mut results, 3) = l_max - r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*array::index_mut(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
            }
        }
        let result_min = array_min_f64(&raw const results);
        let result_max = array_max_f64(&raw const results);
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn multiply(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float64Type::has_nan(&raw const l)
            || Float64Type::has_nan(&raw const r)
            || (Self::is_zeroish(&raw const l)
                && (Float64Type::min(&raw const r) == -Self::INF || Float64Type::max(&raw const r) == Self::INF))
            || (Self::is_zeroish(&raw const r)
                && (Float64Type::min(&raw const l) == -Self::INF || Float64Type::max(&raw const r) == Self::INF));
        // Try to rule out -0.
        let maybe_minuszero = Float64Type::has_minus_zero(&raw const l)
            || Float64Type::has_minus_zero(&raw const r)
            || (Self::is_zeroish(&raw const l) && Float64Type::min(&raw const r) < 0.0)
            || (Self::is_zeroish(&raw const r) && Float64Type::min(&raw const l) < 0.0);
        if Float64Type::has_minus_zero(&raw const l) {
            l = Float64Type::least_upper_bound(&raw const l, &Float64Type::constant(0.0), zone);
        }
        if Float64Type::has_minus_zero(&raw const r) {
            r = Float64Type::least_upper_bound(&raw const r, &Float64Type::constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MultiplyClosure::<64> { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_13_2);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_13_2::construct(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float64Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float64Type::minmax(&raw const r);
        let mut results = rt::room!(array<f64, 4>);
        *array::index_mut(&raw mut results, 0) = l_min * r_min;
        *array::index_mut(&raw mut results, 1) = l_min * r_max;
        *array::index_mut(&raw mut results, 2) = l_max * r_min;
        *array::index_mut(&raw mut results, 3) = l_max * r_max;
        for i in 0..4i32 {
            if isnan_f64(*array::index_mut(&raw mut results, i as usize)) {
                return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
            }
        }
        let mut result_min = array_min_f64(&raw const results);
        let mut result_max = array_max_f64(&raw const results);
        if result_min <= 0.0 && 0.0 <= result_max && (l_min < 0.0 || r_min < 0.0) {
            special_values |= FloatTypeSpecial::MinusZero as u32;
            // Remove -0.
            result_min += 0.0;
            result_max += 0.0;
        }
        // 0 * V8_INFINITY is NaN, regardless of sign
        if ((l_min == -Self::INF || l_max == Self::INF) && (r_min <= 0.0 && 0.0 <= r_max))
            || ((r_min == -Self::INF || r_max == Self::INF) && (l_min <= 0.0 && 0.0 <= l_max))
        {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        let type_ = Self::range(result_min, result_max, special_values, zone);
        type_.base
    }

    #[inline]
    pub unsafe fn divide(l: *const Float64Type, r: *const Float64Type, zone: *mut Zone) -> Type {
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        if Float64Type::is_only_nan(l) || Float64Type::is_only_nan(r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        // If both sides are decently small sets, we produce the product set.
        let combine = DivideClosure::<64> { _empty: 0 };
        if Float64Type::is_set(l) && Float64Type::is_set(r) {
            let result: Type = {
                rt::temp!(t, function_13_2);
                function_13_2::construct(t.p(), combine);
                Self::product_set(l, r, 0, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        let pair { first: l_min, second: l_max } = Float64Type::minmax(l);
        let pair { first: r_min, second: r_max } = Float64Type::minmax(r);
        let maybe_nan = Float64Type::has_nan(l)
            || Self::is_zeroish(r)
            || ((l_min == -Self::INF || l_max == Self::INF) && (r_min == -Self::INF || r_max == Self::INF));
        // Try to rule out -0.
        // -0 / r (r > 0)
        // 0 / r (r < 0)
        let mut maybe_minuszero =
            (Float64Type::has_minus_zero(l) && r_max > 0.0) || (Float64Type::contains(l, 0.0) && r_min < 0.0);
        // if l can be negative and r can be positive, check if it can happen that
        // the division can produce a minus zero. by dividing a small negative
        // number by a large positive number.
        if !maybe_minuszero && l_min < 0.0 && r_max > 0.0 {
            let closest_neg: f64 = if l_max < 0.0 { l_max } else { -5e-324 };
            maybe_minuszero = is_minus_zero_f64(closest_neg / r_max);
        }
        // Repeat the same for a small positive number and a large negative number.
        if !maybe_minuszero && l_max > 0.0 && r_min < 0.0 {
            let closest_pos: f64 = if l_min > 0.0 { l_min } else { 5e-324 };
            maybe_minuszero = is_minus_zero_f64(closest_pos / r_min);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        let r_all_positive = r_min >= 0.0 && !Float64Type::has_minus_zero(r);
        let r_all_negative = r_max < 0.0;
        // If r doesn't span 0, we can try to compute a more precise type.
        if r_all_positive || r_all_negative {
            // If r does not contain 0 or -0, we can compute a range.
            if r_min > 0.0 && !Float64Type::has_minus_zero(r) {
                let mut results = rt::room!(array<f64, 4>);
                *array::index_mut(&raw mut results, 0) = l_min / r_min;
                *array::index_mut(&raw mut results, 1) = l_min / r_max;
                *array::index_mut(&raw mut results, 2) = l_max / r_min;
                *array::index_mut(&raw mut results, 3) = l_max / r_max;
                for res in rt::values(array::begin_mut(&raw mut results).__i, array::end_mut(&raw mut results).__i) {
                    if isnan_f64(res) {
                        return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32)
                            .base;
                    }
                }
                let result_min = array_min_f64(&raw const results);
                let result_max = array_max_f64(&raw const results);
                return Self::range(result_min, result_max, special_values, zone).base;
            }
            // Otherwise we try to check for the sign of the result.
            if l_max < 0.0 {
                if r_all_positive {
                    // All values are negative.
                    return Self::range(-Self::INF, next_smaller_f64(0.0), special_values, zone).base;
                } else {
                    // All values are positive.
                    return Self::range(0.0, Self::INF, special_values, zone).base;
                }
            } else if l_min >= 0.0 && !Float64Type::has_minus_zero(l) {
                if r_all_positive {
                    // All values are positive.
                    return Self::range(0.0, Self::INF, special_values, zone).base;
                } else {
                    // All values are negative.
                    return Self::range(-Self::INF, next_smaller_f64(0.0), special_values, zone).base;
                }
            }
        }
        // Otherwise we give up on a precise type.
        Float64Type::any(special_values).base
    }

    #[inline]
    pub unsafe fn min(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float64Type::has_nan(&raw const l) || Float64Type::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if Float64Type::has_minus_zero(&raw const l) && !(Float64Type::max(&raw const r) < 0.0) {
            maybe_minuszero = true;
            l = Float64Type::least_upper_bound(&raw const l, &Float64Type::constant(0.0), zone);
        }
        if Float64Type::has_minus_zero(&raw const r) && !(Float64Type::max(&raw const l) < 0.0) {
            maybe_minuszero = true;
            r = Float64Type::least_upper_bound(&raw const r, &Float64Type::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MinClosure::<64> { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t, function_13_2);
                function_13_2::construct(t.p(), combine);
                Self::product_set(&raw const l, &raw const r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float64Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float64Type::minmax(&raw const r);
        let min: f64 = rt::min(l_min, r_min);
        let max: f64 = rt::min(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn max(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float64Type::has_nan(&raw const l) || Float64Type::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if Float64Type::has_minus_zero(&raw const l) && !(Float64Type::min(&raw const r) > 0.0) {
            maybe_minuszero = true;
            l = Float64Type::least_upper_bound(&raw const l, &Float64Type::constant(0.0), zone);
        }
        if Float64Type::has_minus_zero(&raw const r) && !(Float64Type::min(&raw const l) > 0.0) {
            maybe_minuszero = true;
            r = Float64Type::least_upper_bound(&raw const r, &Float64Type::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MaxClosure::<64> { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t, function_13_2);
                function_13_2::construct(t.p(), combine);
                Self::product_set(&raw const l, &raw const r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float64Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float64Type::minmax(&raw const r);
        let min: f64 = rt::max(l_min, r_min);
        let max: f64 = rt::max(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn power(l: *const Float64Type, r: *const Float64Type, zone: *mut Zone) -> Type {
        // x ** NaN => Nan.
        if Float64Type::is_only_nan(r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        // x ** +-0 => 1.
        if Float64Type::is_constant_with_value(r, 0.0) || Float64Type::is_only_minus_zero(r) {
            return Float64Type::constant(1.0).base;
        }
        if Float64Type::is_only_nan(l) {
            // NaN ** 0 => 1.
            if Float64Type::contains(r, 0.0) || Float64Type::has_minus_zero(r) {
                return Float64Type::set_initializer_list(
                    initializer_list::<f64>::of(&[1.0]),
                    FloatTypeSpecial::NaN as u32,
                    zone,
                )
                .base;
            }
            // NaN ** x => NaN (x != +-0).
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let mut maybe_nan = Float64Type::has_nan(l) || Float64Type::has_nan(r);
        // +-1 ** +-Infinity => NaN.
        if Float64Type::contains(r, -Self::INF) || Float64Type::contains(r, Self::INF) {
            if Float64Type::contains(l, 1.0) || Float64Type::contains(l, -1.0) {
                maybe_nan = true;
            }
        }
        // a ** b produces NaN if a < 0 && b is fraction.
        if Float64Type::min(l) < 0.0 && !Self::is_integer_set(r) {
            maybe_nan = true;
        }
        // Precise checks for when the result can be -0 is difficult, because of
        // large (negative) exponents. To be safe we add -0 whenever the left hand
        // side can be negative. We might refine this when necessary.
        let maybe_minus_zero = Float64Type::min(l) < 0.0 || Float64Type::has_minus_zero(l);
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minus_zero { FloatTypeSpecial::MinusZero as u32 } else { 0 }
            | Float64Type::special_values(l);
        // If both sides are decently small sets, we produce the product set.
        // Use the same pow implementation as the runtime and constant folding.
        let combine = PowerClosure::<64> { _empty: 0 };
        if Float64Type::is_set(l) && Float64Type::is_set(r) {
            let result: Type = {
                rt::temp!(t, function_13_2);
                function_13_2::construct(t.p(), combine);
                Self::product_set(l, r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        Float64Type::any(special_values).base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchRefinements {
    pub type_getter: function_3<*mut OpIndex, Type>,
    pub type_refiner: function_5<__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>>,
}

impl BranchRefinements {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        type_getter: *mut function_3<*mut OpIndex, Type>,
        type_refiner: *mut function_5<__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>>,
    ) {
        (*this).type_getter = function_3::new_copy(type_getter);
        (*this).type_refiner = function_5::new_copy(type_refiner);
    }
}

impl BranchRefinements {
    pub unsafe fn refine_types(this: *mut Self, condition: *const Operation, then_branch: bool, zone: *mut Zone) {
        let comparison = Operation::try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>(condition);
        if !comparison.is_null() {
            let lhs =
                function_3::call_2(&raw const (*this).type_getter, ComparisonOp::left::<index::Any>(comparison).base);
            let rhs =
                function_3::call_2(&raw const (*this).type_getter, ComparisonOp::right::<index::Any>(comparison).base);
            let is_signed: bool;
            let is_less_than: bool;
            match (*comparison).kind {
                ComparisonOpKind::Equal => {
                    // TODO(nicohartmann@): Add support for equality.
                    return;
                }
                ComparisonOpKind::SignedLessThan => {
                    is_signed = true;
                    is_less_than = true;
                }
                ComparisonOpKind::SignedLessThanOrEqual => {
                    is_signed = true;
                    is_less_than = false;
                }
                ComparisonOpKind::UnsignedLessThan => {
                    is_signed = false;
                    is_less_than = true;
                }
                ComparisonOpKind::UnsignedLessThanOrEqual => {
                    is_signed = false;
                    is_less_than = false;
                }
            }
            rt::local!(l_refined = Type::construct());
            rt::local!(r_refined = Type::construct());
            if Type::is_none(&raw const lhs) || Type::is_none(&raw const rhs) {
                function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>>::call_3(
                    &raw const (*this).type_refiner,
                    ComparisonOp::left::<index::Any>(comparison).base,
                    &Type::none(),
                );
                function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>>::call_3(
                    &raw const (*this).type_refiner,
                    ComparisonOp::right::<index::Any>(comparison).base,
                    &Type::none(),
                );
                return;
            } else if Type::is_any(&raw const lhs) || Type::is_any(&raw const rhs) {
                // If either side has any type, there is not much we can do.
                return;
            }
            match (*comparison).rep.value() {
                RegisterRepresentationEnum::Word32 => {
                    if is_signed {
                        // TODO(nicohartmann@): Support signed comparison.
                        return;
                    }
                    let l = *Type::as_word32(&Typer::truncate_word32_input(&raw const lhs, true, zone).base);
                    let r = *Type::as_word32(&Typer::truncate_word32_input(&raw const rhs, true, zone).base);
                    rt::local!(l_restrict = Type::construct());
                    rt::local!(r_restrict = Type::construct());
                    if is_less_than {
                        pair { first: *l_restrict, second: *r_restrict } = if then_branch {
                            WordOperationTyper::<32>::restriction_for_unsigned_less_than_true(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        } else {
                            WordOperationTyper::<32>::restriction_for_unsigned_less_than_false(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        };
                    } else {
                        pair { first: *l_restrict, second: *r_restrict } = if then_branch {
                            WordOperationTyper::<32>::restriction_for_unsigned_less_than_or_equal_true(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        } else {
                            WordOperationTyper::<32>::restriction_for_unsigned_less_than_or_equal_false(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        };
                    }
                    // Special handling for word32 restriction, because the inputs might
                    // have been truncated from word64 implicitly.
                    *l_refined = Self::refine_word32_type(this, &raw const lhs, l_restrict, zone);
                    *r_refined = Self::refine_word32_type(this, &raw const rhs, r_restrict, zone);
                }
                RegisterRepresentationEnum::Float64 => {
                    let l = *Type::as_float64(&raw const lhs);
                    let r = *Type::as_float64(&raw const rhs);
                    rt::local!(l_restrict = Type::construct());
                    rt::local!(r_restrict = Type::construct());
                    if is_less_than {
                        pair { first: *l_restrict, second: *r_restrict } = if then_branch {
                            FloatOperationTyper::<64>::restriction_for_less_than_true(&raw const l, &raw const r, zone)
                        } else {
                            FloatOperationTyper::<64>::restriction_for_less_than_false(&raw const l, &raw const r, zone)
                        };
                    } else {
                        pair { first: *l_restrict, second: *r_restrict } = if then_branch {
                            FloatOperationTyper::<64>::restriction_for_less_than_or_equal_true(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        } else {
                            FloatOperationTyper::<64>::restriction_for_less_than_or_equal_false(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        };
                    }
                    *l_refined = if Type::is_none(l_restrict) {
                        Type::none()
                    } else {
                        Float64Type::intersect(&raw const l, Type::as_float64(l_restrict), zone)
                    };
                    *r_refined = if Type::is_none(r_restrict) {
                        Type::none()
                    } else {
                        Float64Type::intersect(&raw const r, Type::as_float64(r_restrict), zone)
                    };
                }
                _ => return,
            }
            // In some cases, the refined type is not a subtype of the old type,
            // because it cannot be represented precisely. In this case we keep the
            // old type to be stable.
            if Type::is_subtype_of(l_refined, &raw const lhs) {
                function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>>::call_3(
                    &raw const (*this).type_refiner,
                    ComparisonOp::left::<index::Any>(comparison).base,
                    l_refined,
                );
            }
            if Type::is_subtype_of(r_refined, &raw const rhs) {
                function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>>::call_3(
                    &raw const (*this).type_refiner,
                    ComparisonOp::right::<index::Any>(comparison).base,
                    r_refined,
                );
            }
        }
    }
}
