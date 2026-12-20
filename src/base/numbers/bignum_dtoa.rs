// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/bignum-dtoa.cc, src/base/numbers/bignum-dtoa.h

use crate::lib::span::__Cr_span_af3c9;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numbers::bignum::Bignum;
use crate::src::base::numbers::double::Double;

pub unsafe fn NormalizedExponent(mut significand: usize, mut exponent: i32) -> i32 {
    while (significand & Double::kHiddenBit) == 0 {
        significand = significand << 1;
        exponent = exponent.wrapping_sub(1);
    }
    exponent
}

pub unsafe fn BignumDtoa(
    v: f64,
    mode: BignumDtoaMode,
    requested_digits: i32,
    buffer: __Cr_span_af3c9<i8, *mut i8>,
    length: *mut i32,
    decimal_point: *mut i32,
) {
    let significand = Double::new(v).Significand();
    let is_even = (significand & 1) == 0;
    let exponent = Double::new(v).Exponent();
    let normalized_exponent = NormalizedExponent(significand, exponent);
    // estimated_power might be too low by 1.
    let estimated_power = EstimatePower(normalized_exponent);
    // Shortcut for Fixed.
    // The requested digits correspond to the digits after the point. If the
    // number is much too small, then there is no need in trying to get any
    // digits.
    if mode == BIGNUM_DTOA_FIXED && estimated_power.wrapping_neg().wrapping_sub(1) > requested_digits {
        *buffer.__Cr_op_index_usize_const_83f89(0) = 0;
        *length = 0;
        // Set decimal-point to -requested_digits. This is what Gay does.
        // Note that it should not have any effect anyways since the string is
        // empty.
        *decimal_point = requested_digits.wrapping_neg();
        return;
    }
    rt::local!(numerator, Bignum);
    Bignum::ctor(numerator);
    rt::local!(denominator, Bignum);
    Bignum::ctor(denominator);
    rt::local!(delta_minus, Bignum);
    Bignum::ctor(delta_minus);
    rt::local!(delta_plus, Bignum);
    Bignum::ctor(delta_plus);
    // Make sure the bignum can grow large enough. The smallest double equals
    // 4e-324. In this case the denominator needs fewer than 324*4 binary digits.
    // The maximum double is 1.7976931348623157e308 which needs fewer than
    // 308*4 binary digits.
    let need_boundary_deltas = mode == BIGNUM_DTOA_SHORTEST;
    InitialScaledStartValues(v, estimated_power, need_boundary_deltas, numerator, denominator, delta_minus, delta_plus);
    // We now have v = (numerator / denominator) * 10^estimated_power.
    FixupMultiply10(estimated_power, is_even, decimal_point, numerator, denominator, delta_minus, delta_plus);
    // We now have v = (numerator / denominator) * 10^(decimal_point-1), and
    //  1 <= (numerator + delta_plus) / denominator < 10
    match mode {
        BIGNUM_DTOA_SHORTEST => {
            GenerateShortestDigits(numerator, denominator, delta_minus, delta_plus, is_even, buffer, length);
        }
        BIGNUM_DTOA_FIXED => {
            BignumToFixed(requested_digits, decimal_point, numerator, denominator, buffer, length);
        }
        BIGNUM_DTOA_PRECISION => {
            GenerateCountedDigits(requested_digits, decimal_point, numerator, denominator, buffer, length);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    *buffer.__Cr_op_index_usize_const_83f89(*length as usize) = 0;
}

/// Generates digits from the left to the right and stops when the generated
/// digits yield the shortest decimal representation of v.
/// The procedure starts generating digits from the left to the right and stops
/// when the generated digits yield the shortest decimal representation of v. A
/// decimal representation of v is a number lying closer to v than to any other
/// double, so it converts to v when read.
///
/// This is true if d, the decimal representation, is between m- and m+, the
/// upper and lower boundaries. d must be strictly between them if !is_even.
///           m- := (numerator - delta_minus) / denominator
///           m+ := (numerator + delta_plus) / denominator
///
/// Precondition: 0 <= (numerator+delta_plus) / denominator < 10.
///   If 1 <= (numerator+delta_plus) / denominator < 10 then no leading 0 digit
///   will be produced. This should be the standard precondition.
pub unsafe fn GenerateShortestDigits(
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    delta_minus: *mut Bignum,
    mut delta_plus: *mut Bignum,
    is_even: bool,
    buffer: __Cr_span_af3c9<i8, *mut i8>,
    length: *mut i32,
) {
    // Small optimization: if delta_minus and delta_plus are the same just reuse
    // one of the two bignums.
    if Bignum::Equal(delta_minus, delta_plus) {
        delta_plus = delta_minus;
    }
    *length = 0;
    loop {
        let digit = Bignum::DivideModuloIntBignum(numerator, denominator);
        // digit = numerator / denominator (integer division).
        // numerator = numerator % denominator.
        let v_1 = *length;
        *length = v_1.wrapping_add(1);
        *buffer.__Cr_op_index_usize_const_83f89(v_1 as usize) = (digit as i8).wrapping_add(b'0' as i8);
        // Can we stop already?
        // If the remainder of the division is less than the distance to the lower
        // boundary we can stop. In this case we simply round down (discarding the
        // remainder).
        // Similarly we test if we can round up (using the upper boundary).
        let in_delta_room_minus: bool =
            if is_even { Bignum::LessEqual(numerator, delta_minus) } else { Bignum::Less(numerator, delta_minus) };
        let in_delta_room_plus: bool = if is_even {
            Bignum::PlusCompare(numerator, delta_plus, denominator) >= 0
        } else {
            Bignum::PlusCompare(numerator, delta_plus, denominator) > 0
        };
        if !in_delta_room_minus && !in_delta_room_plus {
            // Prepare for next iteration.
            Bignum::Times10(numerator);
            Bignum::Times10(delta_minus);
            // We optimized delta_plus to be equal to delta_minus (if they share the
            // same value). So don't multiply delta_plus if they point to the same
            // object.
            if delta_minus != delta_plus {
                Bignum::Times10(delta_plus);
            }
        } else if in_delta_room_minus && in_delta_room_plus {
            // Let's see if 2*numerator < denominator.
            // If yes, then the next digit would be < 5 and we can round down.
            let compare = Bignum::PlusCompare(numerator, numerator, denominator);
            if compare < 0 {
                // Remaining digits are less than .5. -> Round down (== do nothing).
            } else if compare > 0 {
                // Remaining digits are more than .5 of denominator. -> Round up.
                // Note that the last digit could not be a '9' as otherwise the whole
                // loop would have stopped earlier.
                // We still have an assert here in case the preconditions were not
                // satisfied.
                let p_2 = buffer.__Cr_op_index_usize_const_83f89((*length).wrapping_sub(1) as usize);
                *p_2 = (*p_2).wrapping_add(1);
            } else {
                // Halfway case.
                // TODO(floitsch): need a way to solve half-way cases.
                //   For now let's round towards even (since this is what Gay seems to
                //   do).

                if (*buffer.__Cr_op_index_usize_const_83f89((*length).wrapping_sub(1) as usize) as i32)
                    .wrapping_sub(b'0' as i32)
                    % 2
                    == 0
                {
                    // Round down => Do nothing.
                } else {
                    let p_3 = buffer.__Cr_op_index_usize_const_83f89((*length).wrapping_sub(1) as usize);
                    *p_3 = (*p_3).wrapping_add(1);
                }
            }
            return;
        } else if in_delta_room_minus {
            // Round down (== do nothing).
            return;
        } else {
            // in_delta_room_plus
            // Round up.
            // Note again that the last digit could not be '9' since this would have
            // stopped the loop earlier.
            // We still have an DCHECK here, in case the preconditions were not
            // satisfied.
            let p_4 = buffer.__Cr_op_index_usize_const_83f89((*length).wrapping_sub(1) as usize);
            *p_4 = (*p_4).wrapping_add(1);
            return;
        }
    }
}

/// Generates 'count' digits of numerator/denominator.
/// Once 'count' digits have been produced rounds the result depending on the
/// remainder (remainders of exactly .5 round upwards). Might update the
/// decimal_point when rounding up (for example for 0.9999).
/// Let v = numerator / denominator < 10.
/// Then we generate 'count' digits of d = x.xxxxx... (without the decimal point)
/// from left to right. Once 'count' digits have been produced we decide wether
/// to round up or down. Remainders of exactly .5 round upwards. Numbers such
/// as 9.999999 propagate a carry all the way, and change the
/// exponent (decimal_point), when rounding upwards.
pub unsafe fn GenerateCountedDigits(
    count: i32,
    decimal_point: *mut i32,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    buffer: __Cr_span_af3c9<i8, *mut i8>,
    length: *mut i32,
) {
    for i in 0..count.wrapping_sub(1) {
        let mut digit = Bignum::DivideModuloIntBignum(numerator, denominator);
        // digit = numerator / denominator (integer division).
        // numerator = numerator % denominator.
        *buffer.__Cr_op_index_usize_const_83f89(i as usize) = (digit as i8).wrapping_add(b'0' as i8);
        // Prepare for next iteration.
        Bignum::Times10(numerator);
    }
    // Generate the last digit.
    let mut digit = Bignum::DivideModuloIntBignum(numerator, denominator);
    if Bignum::PlusCompare(numerator, numerator, denominator) >= 0 {
        digit = digit.wrapping_add(1);
    }
    *buffer.__Cr_op_index_usize_const_83f89(count.wrapping_sub(1) as usize) = (digit as i8).wrapping_add(b'0' as i8);
    // Correct bad digits (in case we had a sequence of '9's). Propagate the
    // carry until we hat a non-'9' or til we reach the first digit.
    let mut i = count.wrapping_sub(1);
    while i > 0 {
        if *buffer.__Cr_op_index_usize_const_83f89(i as usize) as i32 != b'0' as i32 + 10 {
            break;
        }
        *buffer.__Cr_op_index_usize_const_83f89(i as usize) = b'0' as i8;
        let p_1 = buffer.__Cr_op_index_usize_const_83f89(i.wrapping_sub(1) as usize);
        *p_1 = (*p_1).wrapping_add(1);
        i = i.wrapping_sub(1);
    }
    if *buffer.__Cr_op_index_usize_const_83f89(0) as i32 == b'0' as i32 + 10 {
        // Propagate a carry past the top place.
        *buffer.__Cr_op_index_usize_const_83f89(0) = b'1' as i8;
        *decimal_point = (*decimal_point).wrapping_add(1);
    }
    *length = count;
}

/// Generates 'requested_digits' after the decimal point.
/// Generates 'requested_digits' after the decimal point. It might omit
/// trailing '0's. If the input number is too small then no digits at all are
/// generated (ex.: 2 fixed digits for 0.00001).
///
/// Input verifies:  1 <= (numerator + delta) / denominator < 10.
pub unsafe fn BignumToFixed(
    requested_digits: i32,
    decimal_point: *mut i32,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    buffer: __Cr_span_af3c9<i8, *mut i8>,
    length: *mut i32,
) {
    // Note that we have to look at more than just the requested_digits, since
    // a number could be rounded up. Example: v=0.5 with requested_digits=0.
    // Even though the power of v equals 0 we can't just stop here.
    if (*decimal_point).wrapping_neg() > requested_digits {
        // The number is definitively too small.
        // Ex: 0.001 with requested_digits == 1.
        // Set decimal-point to -requested_digits. This is what Gay does.
        // Note that it should not have any effect anyways since the string is
        // empty.
        *decimal_point = requested_digits.wrapping_neg();
        *length = 0;
    } else if (*decimal_point).wrapping_neg() == requested_digits {
        // We only need to verify if the number rounds down or up.
        // Ex: 0.04 and 0.06 with requested_digits == 1.
        // Initially the fraction lies in range (1, 10]. Multiply the denominator
        // by 10 so that we can compare more easily.
        Bignum::Times10(denominator);
        if Bignum::PlusCompare(numerator, numerator, denominator) >= 0 {
            // If the fraction is >= 0.5 then we have to include the rounded
            // digit.
            *buffer.__Cr_op_index_usize_const_83f89(0) = b'1' as i8;
            *length = 1;
            *decimal_point = (*decimal_point).wrapping_add(1);
        } else {
            // Note that we caught most of similar cases earlier.
            *length = 0;
        }
        return;
    } else {
        // The requested digits correspond to the digits after the point.
        // The variable 'needed_digits' includes the digits before the point.
        let needed_digits = (*decimal_point).wrapping_add(requested_digits);
        GenerateCountedDigits(needed_digits, decimal_point, numerator, denominator, buffer, length);
    }
}

/// Forward declarations:
/// Returns an estimation of k such that 10^(k-1) <= v < 10^k.
/// Returns an estimation of k such that 10^(k-1) <= v < 10^k where
/// v = f * 2^exponent and 2^52 <= f < 2^53.
/// v is hence a normalized double with the given exponent. The output is an
/// approximation for the exponent of the decimal approimation .digits * 10^k.
///
/// The result might undershoot by 1 in which case 10^k <= v < 10^k+1.
/// Note: this property holds for v's upper boundary m+ too.
///    10^k <= m+ < 10^k+1.
///   (see explanation below).
///
/// Examples:
///  EstimatePower(0)   => 16
///  EstimatePower(-52) => 0
///
/// Note: e >= 0 => EstimatedPower(e) > 0. No similar claim can be made for e<0.
pub unsafe fn EstimatePower(exponent: i32) -> i32 {
    // This function estimates log10 of v where v = f*2^e (with e == exponent).
    // Note that 10^floor(log10(v)) <= v, but v <= 10^ceil(log10(v)).
    // Note that f is bounded by its container size. Let p = 53 (the double's
    // significand size). Then 2^(p-1) <= f < 2^p.
    //
    // Given that log10(v) == log2(v)/log2(10) and e+(len(f)-1) is quite close
    // to log2(v) the function is simplified to (e+(len(f)-1)/log2(10)).
    // The computed number undershoots by less than 0.631 (when we compute log3
    // and not log10).
    //
    // Optimization: since we only need an approximated result this computation
    // can be performed on 64 bit integers. On x86/x64 architecture the speedup is
    // not really measurable, though.
    //
    // Since we want to avoid overshooting we decrement by 1e10 so that
    // floating-point imprecisions don't affect us.
    //
    // Explanation for v's boundary m+: the computation takes advantage of
    // the fact that 2^(p-1) <= f < 2^p. Boundaries still satisfy this requirement
    // (even for denormals where the delta can be much more important).

    let k1Log10: f64 = 0.30102999566398114; // 1/lg(10)
    // For doubles len(f) == 53 (don't forget the hidden bit).
    let kSignificandSize: i32 = 53;
    let estimate: f64 =
        rt::math::ceil(exponent.wrapping_add(kSignificandSize).wrapping_sub(1) as f64 * k1Log10 - 1e-10);
    rt::f64_to_i32(estimate)
}

/// See comments for InitialScaledStartValues.
pub unsafe fn InitialScaledStartValuesPositiveExponent(
    v: f64,
    estimated_power: i32,
    need_boundary_deltas: bool,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    delta_minus: *mut Bignum,
    delta_plus: *mut Bignum,
) {
    // A positive exponent implies a positive power.
    // Since the estimated_power is positive we simply multiply the denominator
    // by 10^estimated_power.

    // numerator = v.
    Bignum::AssignUInt64(numerator, Double::new(v).Significand());
    Bignum::ShiftLeft(numerator, Double::new(v).Exponent());
    // denominator = 10^estimated_power.
    Bignum::AssignPowerUInt16(denominator, 10, estimated_power);
    if need_boundary_deltas {
        // Introduce a common denominator so that the deltas to the boundaries are
        // integers.
        Bignum::ShiftLeft(denominator, 1);
        Bignum::ShiftLeft(numerator, 1);
        // Let v = f * 2^e, then m+ - v = 1/2 * 2^e; With the common
        // denominator (of 2) delta_plus equals 2^e.
        Bignum::AssignUInt16(delta_plus, 1);
        Bignum::ShiftLeft(delta_plus, Double::new(v).Exponent());
        // Same for delta_minus (with adjustments below if f == 2^p-1).
        Bignum::AssignUInt16(delta_minus, 1);
        Bignum::ShiftLeft(delta_minus, Double::new(v).Exponent());
        // If the significand (without the hidden bit) is 0, then the lower
        // boundary is closer than just half a ulp (unit in the last place).
        // There is only one exception: if the next lower number is a denormal then
        // the distance is 1 ulp. This cannot be the case for exponent >= 0 (but we
        // have to test it in the other function where exponent < 0).
        let v_bits = Double::new(v).AsUint64();
        if (v_bits & Double::kSignificandMask) == 0 {
            // The lower boundary is closer at half the distance of "normal" numbers.
            // Increase the common denominator and adapt all but the delta_minus.
            Bignum::ShiftLeft(denominator, 1); // *2
            Bignum::ShiftLeft(numerator, 1); // *2
            Bignum::ShiftLeft(delta_plus, 1); // *2
        }
    }
}

/// See comments for InitialScaledStartValues
pub unsafe fn InitialScaledStartValuesNegativeExponentPositivePower(
    v: f64,
    estimated_power: i32,
    need_boundary_deltas: bool,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    delta_minus: *mut Bignum,
    delta_plus: *mut Bignum,
) {
    let significand = Double::new(v).Significand();
    let exponent = Double::new(v).Exponent();
    // v = f * 2^e with e < 0, and with estimated_power >= 0.
    // This means that e is close to 0 (have a look at how estimated_power is
    // computed).

    // numerator = significand
    //  since v = significand * 2^exponent this is equivalent to
    //  numerator = v * / 2^-exponent
    Bignum::AssignUInt64(numerator, significand);
    // denominator = 10^estimated_power * 2^-exponent (with exponent < 0)
    Bignum::AssignPowerUInt16(denominator, 10, estimated_power);
    Bignum::ShiftLeft(denominator, exponent.wrapping_neg());
    if need_boundary_deltas {
        // Introduce a common denominator so that the deltas to the boundaries are
        // integers.
        Bignum::ShiftLeft(denominator, 1);
        Bignum::ShiftLeft(numerator, 1);
        // Let v = f * 2^e, then m+ - v = 1/2 * 2^e; With the common
        // denominator (of 2) delta_plus equals 2^e.
        // Given that the denominator already includes v's exponent the distance
        // to the boundaries is simply 1.
        Bignum::AssignUInt16(delta_plus, 1);
        // Same for delta_minus (with adjustments below if f == 2^p-1).
        Bignum::AssignUInt16(delta_minus, 1);
        // If the significand (without the hidden bit) is 0, then the lower
        // boundary is closer than just one ulp (unit in the last place).
        // There is only one exception: if the next lower number is a denormal
        // then the distance is 1 ulp. Since the exponent is close to zero
        // (otherwise estimated_power would have been negative) this cannot happen
        // here either.
        let v_bits = Double::new(v).AsUint64();
        if (v_bits & Double::kSignificandMask) == 0 {
            // The lower boundary is closer at half the distance of "normal" numbers.
            // Increase the denominator and adapt all but the delta_minus.
            Bignum::ShiftLeft(denominator, 1); // *2
            Bignum::ShiftLeft(numerator, 1); // *2
            Bignum::ShiftLeft(delta_plus, 1); // *2
        }
    }
}

/// See comments for InitialScaledStartValues
pub unsafe fn InitialScaledStartValuesNegativeExponentNegativePower(
    v: f64,
    estimated_power: i32,
    need_boundary_deltas: bool,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    delta_minus: *mut Bignum,
    delta_plus: *mut Bignum,
) {
    let kMinimalNormalizedExponent: usize = 0x0010_0000_0000_0000;
    let significand = Double::new(v).Significand();
    let exponent = Double::new(v).Exponent();
    // Instead of multiplying the denominator with 10^estimated_power we
    // multiply all values (numerator and deltas) by 10^-estimated_power.

    // Use numerator as temporary container for power_ten.
    let power_ten = numerator;
    Bignum::AssignPowerUInt16(power_ten, 10, estimated_power.wrapping_neg());
    if need_boundary_deltas {
        // Since power_ten == numerator we must make a copy of 10^estimated_power
        // before we complete the computation of the numerator.
        // delta_plus = delta_minus = 10^estimated_power
        Bignum::AssignBignum(delta_plus, power_ten);
        Bignum::AssignBignum(delta_minus, power_ten);
    }
    // numerator = significand * 2 * 10^-estimated_power
    //  since v = significand * 2^exponent this is equivalent to
    // numerator = v * 10^-estimated_power * 2 * 2^-exponent.
    // Remember: numerator has been abused as power_ten. So no need to assign it
    //  to itself.
    Bignum::MultiplyByUInt64(numerator, significand);
    // denominator = 2 * 2^-exponent with exponent < 0.
    Bignum::AssignUInt16(denominator, 1);
    Bignum::ShiftLeft(denominator, exponent.wrapping_neg());
    if need_boundary_deltas {
        // Introduce a common denominator so that the deltas to the boundaries are
        // integers.
        Bignum::ShiftLeft(numerator, 1);
        Bignum::ShiftLeft(denominator, 1);
        // With this shift the boundaries have their correct value, since
        // delta_plus = 10^-estimated_power, and
        // delta_minus = 10^-estimated_power.
        // These assignments have been done earlier.

        // The special case where the lower boundary is twice as close.
        // This time we have to look out for the exception too.
        let v_bits = Double::new(v).AsUint64();
        // The only exception where a significand == 0 has its boundaries at
        // "normal" distances:
        if (v_bits & Double::kSignificandMask) == 0 && (v_bits & Double::kExponentMask) != kMinimalNormalizedExponent {
            Bignum::ShiftLeft(numerator, 1); // *2
            Bignum::ShiftLeft(denominator, 1); // *2
            Bignum::ShiftLeft(delta_plus, 1); // *2
        }
    }
}

/// Computes v / 10^estimated_power exactly, as a ratio of two bignums, numerator
/// and denominator.
/// Let v = significand * 2^exponent.
/// Computes v / 10^estimated_power exactly, as a ratio of two bignums, numerator
/// and denominator. The functions GenerateShortestDigits and
/// GenerateCountedDigits will then convert this ratio to its decimal
/// representation d, with the required accuracy.
/// Then d * 10^estimated_power is the representation of v.
/// (Note: the fraction and the estimated_power might get adjusted before
/// generating the decimal representation.)
///
/// The initial start values consist of:
///  - a scaled numerator: s.t. numerator/denominator == v / 10^estimated_power.
///  - a scaled (common) denominator.
///  optionally (used by GenerateShortestDigits to decide if it has the shortest
///  decimal converting back to v):
///  - v - m-: the distance to the lower boundary.
///  - m+ - v: the distance to the upper boundary.
///
/// v, m+, m-, and therefore v - m- and m+ - v all share the same denominator.
///
/// Let ep == estimated_power, then the returned values will satisfy:
///  v / 10^ep = numerator / denominator.
///  v's boundarys m- and m+:
///    m- / 10^ep == v / 10^ep - delta_minus / denominator
///    m+ / 10^ep == v / 10^ep + delta_plus / denominator
///  Or in other words:
///    m- == v - delta_minus * 10^ep / denominator;
///    m+ == v + delta_plus * 10^ep / denominator;
///
/// Since 10^(k-1) <= v < 10^k    (with k == estimated_power)
///  or       10^k <= v < 10^(k+1)
///  we then have 0.1 <= numerator/denominator < 1
///           or    1 <= numerator/denominator < 10
///
/// It is then easy to kickstart the digit-generation routine.
///
/// The boundary-deltas are only filled if need_boundary_deltas is set.
pub unsafe fn InitialScaledStartValues(
    v: f64,
    estimated_power: i32,
    need_boundary_deltas: bool,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    delta_minus: *mut Bignum,
    delta_plus: *mut Bignum,
) {
    if Double::new(v).Exponent() >= 0 {
        InitialScaledStartValuesPositiveExponent(
            v,
            estimated_power,
            need_boundary_deltas,
            numerator,
            denominator,
            delta_minus,
            delta_plus,
        );
    } else if estimated_power >= 0 {
        InitialScaledStartValuesNegativeExponentPositivePower(
            v,
            estimated_power,
            need_boundary_deltas,
            numerator,
            denominator,
            delta_minus,
            delta_plus,
        );
    } else {
        InitialScaledStartValuesNegativeExponentNegativePower(
            v,
            estimated_power,
            need_boundary_deltas,
            numerator,
            denominator,
            delta_minus,
            delta_plus,
        );
    }
}

/// Multiplies numerator/denominator so that its values lies in the range 1-10.
/// Returns decimal_point s.t.
///  v = numerator'/denominator' * 10^(decimal_point-1)
///     where numerator' and denominator' are the values of numerator and
///     denominator after the call to this function.
/// This routine multiplies numerator/denominator so that its values lies in the
/// range 1-10. That is after a call to this function we have:
///    1 <= (numerator + delta_plus) /denominator < 10.
/// Let numerator the input before modification and numerator' the argument
/// after modification, then the output-parameter decimal_point is such that
///  numerator / denominator * 10^estimated_power ==
///    numerator' / denominator' * 10^(decimal_point - 1)
/// In some cases estimated_power was too low, and this is already the case. We
/// then simply adjust the power so that 10^(k-1) <= v < 10^k (with k ==
/// estimated_power) but do not touch the numerator or denominator.
/// Otherwise the routine multiplies the numerator and the deltas by 10.
pub unsafe fn FixupMultiply10(
    estimated_power: i32,
    is_even: bool,
    decimal_point: *mut i32,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    delta_minus: *mut Bignum,
    delta_plus: *mut Bignum,
) {
    let in_range: bool = if is_even {
        // For IEEE doubles half-way cases (in decimal system numbers ending with 5)
        // are rounded to the closest floating-point number with even significand.
        Bignum::PlusCompare(numerator, delta_plus, denominator) >= 0
    } else {
        Bignum::PlusCompare(numerator, delta_plus, denominator) > 0
    };
    if in_range {
        // Since numerator + delta_plus >= denominator we already have
        // 1 <= numerator/denominator < 10. Simply update the estimated_power.
        *decimal_point = estimated_power.wrapping_add(1);
    } else {
        *decimal_point = estimated_power;
        Bignum::Times10(numerator);
        if Bignum::Equal(delta_minus, delta_plus) {
            Bignum::Times10(delta_minus);
            Bignum::AssignBignum(delta_plus, delta_minus);
        } else {
            Bignum::Times10(delta_minus);
            Bignum::Times10(delta_plus);
        }
    }
}

pub type BignumDtoaMode = u32;
/// Return the shortest correct representation.
/// For example the output of 0.299999999999999988897 is (the less accurate but
/// correct) 0.3.
pub const BIGNUM_DTOA_SHORTEST: BignumDtoaMode = 0;
/// Return a fixed number of digits after the decimal point.
/// For instance fixed(0.1, 4) becomes 0.1000
/// If the input number is big, the output will be big.
pub const BIGNUM_DTOA_FIXED: BignumDtoaMode = 1;
/// Return a fixed number of digits, no matter what the exponent is.
pub const BIGNUM_DTOA_PRECISION: BignumDtoaMode = 2;
