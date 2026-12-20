// From third_party/fast_float/src/include/fast_float/digit_comparison.h

use crate::lib::__bit::bit_cast::__Cr_bit_cast_T_34_6f73d;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_8171f;
use crate::third_party::fast_float::src::include::fast_float::ascii_number::{
    parse_eight_digits_unrolled_i8, parse_eight_digits_unrolled_u16, parsed_number_string_t,
};
use crate::third_party::fast_float::src::include::fast_float::bigint::bigint;
use crate::third_party::fast_float::src::include::fast_float::float_common::{
    adjusted_mantissa, binary_format_f64, cpp20_and_in_constexpr, int_cmp_len, int_cmp_zeros, invalid_am_bias, span,
    to_float_f64,
};

/// 1e0 to 1e19
pub static powers_of_ten_uint64: rt::Const<[usize; 20]> = rt::Const::new([
    1,
    10,
    100,
    1000,
    10000,
    100000,
    1000000,
    10000000,
    100000000,
    1000000000,
    10000000000,
    100000000000,
    1000000000000,
    10000000000000,
    100000000000000,
    1000000000000000,
    10000000000000000,
    100000000000000000,
    1000000000000000000,
    10000000000000000000,
]);

/// calculate the exponent, in scientific notation, of the number.
/// this algorithm is not even close to optimized, but it has no practical
/// effect on performance: in order to have a faster algorithm, we'd need
/// to slow down performance for faster algorithms, and this is still fast.
#[inline(always)]
pub unsafe fn scientific_exponent(mut mantissa: usize, mut exponent: i32) -> i32 {
    while mantissa >= 10000 {
        mantissa = mantissa / 10000;
        exponent = exponent.wrapping_add(4);
    }
    while mantissa >= 100 {
        mantissa = mantissa / 100;
        exponent = exponent.wrapping_add(2);
    }
    while mantissa >= 10 {
        mantissa = mantissa / 10;
        exponent = exponent.wrapping_add(1);
    }
    exponent
}

/// this converts a native floating-point number to an extended-precision float.
#[inline(always)]
pub unsafe fn to_extended_f64(value: f64) -> adjusted_mantissa {
    let exponent_mask: usize = 0x7ff0000000000000;
    let mantissa_mask: usize = 0xfffffffffffff;
    let hidden_bit_mask: usize = 4503599627370496;
    let mut am = adjusted_mantissa::new();
    let bias = binary_format_f64::mantissa_explicit_bits().wrapping_sub(binary_format_f64::minimum_exponent());
    let bits = __Cr_bit_cast_T_34_6f73d::<f64, usize>(&raw const value);
    if (bits & exponent_mask) == 0 {
        // denormal
        am.power2 = 1i32.wrapping_sub(bias);
        am.mantissa = bits & mantissa_mask;
    } else {
        // normal
        am.power2 = (bits & exponent_mask).wrapping_shr(binary_format_f64::mantissa_explicit_bits() as u32) as i32;
        am.power2 = am.power2.wrapping_sub(bias);
        am.mantissa = (bits & mantissa_mask) | hidden_bit_mask;
    }
    am
}

/// get the extended precision value of the halfway point between b and b+u.
/// we are given a native float that represents b, so we need to adjust it
/// halfway between b and b+u.
#[inline(always)]
pub unsafe fn to_extended_halfway_f64(value: f64) -> adjusted_mantissa {
    let mut am = to_extended_f64(value);
    am.mantissa <<= 1;
    am.mantissa = am.mantissa.wrapping_add(1);
    am.power2 = am.power2.wrapping_sub(1);
    am
}

/// round an extended-precision float to the nearest machine float.
#[inline(always)]
pub unsafe fn fast_float_round_f64_Lambda_adjusted_mantissa_ref_Lambda_105_f07e7(
    am: *mut adjusted_mantissa,
    cb: positive_digit_comp_f64_Lambda,
) {
    let mantissa_shift: i32 = 64i32.wrapping_sub(binary_format_f64::mantissa_explicit_bits()).wrapping_sub(1);
    if (*am).power2.wrapping_neg() >= mantissa_shift {
        // have a denormal float
        let shift = (*am).power2.wrapping_neg().wrapping_add(1);
        positive_digit_comp_f64_Lambda::call(&raw const cb, am, if shift < 64 { shift } else { 64 });
        // check for round-up: if rounding-nearest carried us to the hidden bit.
        (*am).power2 = if (*am).mantissa < 1usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32) {
            0
        } else {
            1
        };
        return;
    }
    // have a normal float, use the default shift.
    positive_digit_comp_f64_Lambda::call(&raw const cb, am, mantissa_shift);
    // check for carry
    if (*am).mantissa >= 2usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32) {
        (*am).mantissa = 1usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32);
        (*am).power2 = (*am).power2.wrapping_add(1);
    }
    // check for infinite: we could have carried to an infinite power
    (*am).mantissa &= !1usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32);
    if (*am).power2 >= binary_format_f64::infinite_power() {
        (*am).power2 = binary_format_f64::infinite_power();
        (*am).mantissa = 0;
    }
}

#[inline(always)]
pub unsafe fn fast_float_round_f64_Lambda_adjusted_mantissa_ref_Lambda_105_68dbd(
    am: *mut adjusted_mantissa,
    cb: negative_digit_comp_f64_Lambda_374,
) {
    let mantissa_shift: i32 = 64i32.wrapping_sub(binary_format_f64::mantissa_explicit_bits()).wrapping_sub(1);
    if (*am).power2.wrapping_neg() >= mantissa_shift {
        // have a denormal float
        let shift = (*am).power2.wrapping_neg().wrapping_add(1);
        negative_digit_comp_f64_Lambda_374::call(&raw const cb, am, if shift < 64 { shift } else { 64 });
        // check for round-up: if rounding-nearest carried us to the hidden bit.
        (*am).power2 = if (*am).mantissa < 1usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32) {
            0
        } else {
            1
        };
        return;
    }
    // have a normal float, use the default shift.
    negative_digit_comp_f64_Lambda_374::call(&raw const cb, am, mantissa_shift);
    // check for carry
    if (*am).mantissa >= 2usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32) {
        (*am).mantissa = 1usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32);
        (*am).power2 = (*am).power2.wrapping_add(1);
    }
    // check for infinite: we could have carried to an infinite power
    (*am).mantissa &= !1usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32);
    if (*am).power2 >= binary_format_f64::infinite_power() {
        (*am).power2 = binary_format_f64::infinite_power();
        (*am).mantissa = 0;
    }
}

#[inline(always)]
pub unsafe fn fast_float_round_f64_Lambda_adjusted_mantissa_ref_Lambda_105_4664f(
    am: *mut adjusted_mantissa,
    cb: negative_digit_comp_f64_Lambda_396,
) {
    let mantissa_shift: i32 = 64i32.wrapping_sub(binary_format_f64::mantissa_explicit_bits()).wrapping_sub(1);
    if (*am).power2.wrapping_neg() >= mantissa_shift {
        // have a denormal float
        let shift = (*am).power2.wrapping_neg().wrapping_add(1);
        negative_digit_comp_f64_Lambda_396::call(&raw const cb, am, if shift < 64 { shift } else { 64 });
        // check for round-up: if rounding-nearest carried us to the hidden bit.
        (*am).power2 = if (*am).mantissa < 1usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32) {
            0
        } else {
            1
        };
        return;
    }
    // have a normal float, use the default shift.
    negative_digit_comp_f64_Lambda_396::call(&raw const cb, am, mantissa_shift);
    // check for carry
    if (*am).mantissa >= 2usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32) {
        (*am).mantissa = 1usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32);
        (*am).power2 = (*am).power2.wrapping_add(1);
    }
    // check for infinite: we could have carried to an infinite power
    (*am).mantissa &= !1usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32);
    if (*am).power2 >= binary_format_f64::infinite_power() {
        (*am).power2 = binary_format_f64::infinite_power();
        (*am).mantissa = 0;
    }
}

#[inline(always)]
pub unsafe fn fast_float_round_nearest_tie_even_Lambda_adjusted_mantissa_ref_i32_Lambda_140_0f9c7(
    am: *mut adjusted_mantissa,
    shift: i32,
    cb: positive_digit_comp_f64_Lambda_call_Lambda,
) {
    let mask: usize = if shift == 64 { usize::MAX } else { 1usize.wrapping_shl(shift as u32).wrapping_sub(1) };
    let halfway: usize = if shift == 0 { 0 } else { 1usize.wrapping_shl(shift.wrapping_sub(1) as u32) };
    let truncated_bits = (*am).mantissa & mask;
    let is_above = truncated_bits > halfway;
    let is_halfway = truncated_bits == halfway;
    // shift digits into position
    if shift == 64 {
        (*am).mantissa = 0;
    } else {
        (*am).mantissa = (*am).mantissa.wrapping_shr(shift as u32);
    }
    (*am).power2 = (*am).power2.wrapping_add(shift);
    let is_odd = ((*am).mantissa & 1) == 1;
    (*am).mantissa = (*am).mantissa.wrapping_add(positive_digit_comp_f64_Lambda_call_Lambda::call(
        &raw const cb,
        is_odd,
        is_halfway,
        is_above,
    ) as usize);
}

#[inline(always)]
pub unsafe fn fast_float_round_nearest_tie_even_Lambda_adjusted_mantissa_ref_i32_Lambda_140_0e6dd(
    am: *mut adjusted_mantissa,
    shift: i32,
    cb: negative_digit_comp_f64_Lambda_call_Lambda,
) {
    let mask: usize = if shift == 64 { usize::MAX } else { 1usize.wrapping_shl(shift as u32).wrapping_sub(1) };
    let halfway: usize = if shift == 0 { 0 } else { 1usize.wrapping_shl(shift.wrapping_sub(1) as u32) };
    let truncated_bits = (*am).mantissa & mask;
    let is_above = truncated_bits > halfway;
    let is_halfway = truncated_bits == halfway;
    // shift digits into position
    if shift == 64 {
        (*am).mantissa = 0;
    } else {
        (*am).mantissa = (*am).mantissa.wrapping_shr(shift as u32);
    }
    (*am).power2 = (*am).power2.wrapping_add(shift);
    let is_odd = ((*am).mantissa & 1) == 1;
    (*am).mantissa = (*am).mantissa.wrapping_add(negative_digit_comp_f64_Lambda_call_Lambda::call(
        &raw const cb,
        is_odd,
        is_halfway,
        is_above,
    ) as usize);
}

#[inline(always)]
pub unsafe fn round_down(am: *mut adjusted_mantissa, shift: i32) {
    if shift == 64 {
        (*am).mantissa = 0;
    } else {
        (*am).mantissa = (*am).mantissa.wrapping_shr(shift as u32);
    }
    (*am).power2 = (*am).power2.wrapping_add(shift);
}

#[inline(always)]
pub unsafe fn skip_zeros_u16(first: *mut *const u16, last: *const u16) {
    let mut val: usize = 0;
    while !cpp20_and_in_constexpr() && __Cr_distance_T_T_73_8171f::<u16>(*first, last) >= int_cmp_len::<u16>() as isize
    {
        val = (*first as *const usize).read_unaligned();
        if val != int_cmp_zeros::<u16>() {
            break;
        }
        *first = (*first).offset(int_cmp_len::<u16>() as isize);
    }
    while *first != last {
        if **first != b'0' as u16 {
            break;
        }
        *first = (*first).add(1);
    }
}

#[inline(always)]
pub unsafe fn skip_zeros_i8(first: *mut *const i8, last: *const i8) {
    let mut val: usize = 0;
    while !cpp20_and_in_constexpr() && __Cr_distance_T_T_73_8171f::<i8>(*first, last) >= int_cmp_len::<i8>() as isize {
        val = (*first as *const usize).read_unaligned();
        if val != int_cmp_zeros::<i8>() {
            break;
        }
        *first = (*first).offset(int_cmp_len::<i8>() as isize);
    }
    while *first != last {
        if **first as u8 != b'0' {
            break;
        }
        *first = (*first).add(1);
    }
}

/// determine if any non-zero digits were truncated.
/// all characters must be valid digits.
#[inline(always)]
pub unsafe fn is_truncated_u16_u16_ptr(mut first: *const u16, last: *const u16) -> bool {
    // do 8-bit optimizations, can just compare to 8 literal 0s.
    let mut val: usize = 0;
    while !cpp20_and_in_constexpr() && __Cr_distance_T_T_73_8171f::<u16>(first, last) >= int_cmp_len::<u16>() as isize {
        val = (first as *const usize).read_unaligned();
        if val != int_cmp_zeros::<u16>() {
            return true;
        }
        first = first.offset(int_cmp_len::<u16>() as isize);
    }
    while first != last {
        if *first != b'0' as u16 {
            return true;
        }
        first = first.add(1);
    }
    false
}

#[inline(always)]
pub unsafe fn is_truncated_i8_i8_ptr(mut first: *const i8, last: *const i8) -> bool {
    // do 8-bit optimizations, can just compare to 8 literal 0s.
    let mut val: usize = 0;
    while !cpp20_and_in_constexpr() && __Cr_distance_T_T_73_8171f::<i8>(first, last) >= int_cmp_len::<i8>() as isize {
        val = (first as *const usize).read_unaligned();
        if val != int_cmp_zeros::<i8>() {
            return true;
        }
        first = first.offset(int_cmp_len::<i8>() as isize);
    }
    while first != last {
        if *first as u8 != b'0' {
            return true;
        }
        first = first.add(1);
    }
    false
}

#[inline(always)]
pub unsafe fn is_truncated_u16(s: span<u16>) -> bool { is_truncated_u16_u16_ptr(s.ptr, s.ptr.add(s.len())) }

#[inline(always)]
pub unsafe fn is_truncated_i8(s: span<i8>) -> bool { is_truncated_i8_i8_ptr(s.ptr, s.ptr.add(s.len())) }

#[inline(always)]
pub unsafe fn parse_eight_digits_u16(p: *mut *const u16, value: *mut usize, counter: *mut usize, count: *mut usize) {
    *value = (*value).wrapping_mul(100000000).wrapping_add(parse_eight_digits_unrolled_u16(*p) as usize);
    *p = (*p).add(8);
    *counter = (*counter).wrapping_add(8);
    *count = (*count).wrapping_add(8);
}

#[inline(always)]
pub unsafe fn parse_eight_digits_i8(p: *mut *const i8, value: *mut usize, counter: *mut usize, count: *mut usize) {
    *value = (*value).wrapping_mul(100000000).wrapping_add(parse_eight_digits_unrolled_i8(*p) as usize);
    *p = (*p).add(8);
    *counter = (*counter).wrapping_add(8);
    *count = (*count).wrapping_add(8);
}

#[inline(always)]
pub unsafe fn parse_one_digit_u16(p: *mut *const u16, value: *mut usize, counter: *mut usize, count: *mut usize) {
    *value = (*value).wrapping_mul(10).wrapping_add((**p as i32).wrapping_sub(b'0' as i32) as usize);
    *p = (*p).add(1);
    *counter = (*counter).wrapping_add(1);
    *count = (*count).wrapping_add(1);
}

#[inline(always)]
pub unsafe fn parse_one_digit_i8(p: *mut *const i8, value: *mut usize, counter: *mut usize, count: *mut usize) {
    *value = (*value).wrapping_mul(10).wrapping_add((**p as i32).wrapping_sub(b'0' as i32) as usize);
    *p = (*p).add(1);
    *counter = (*counter).wrapping_add(1);
    *count = (*count).wrapping_add(1);
}

#[inline(always)]
pub unsafe fn add_native(big: *mut bigint, power: usize, value: usize) {
    bigint::mul(big, power);
    bigint::add(big, value);
}

#[inline(always)]
pub unsafe fn round_up_bigint(big: *mut bigint, count: *mut usize) {
    // need to round-up the digits, but need to avoid rounding
    // ....9999 to ...10000, which could cause a false halfway point.
    add_native(big, 10, 1);
    *count = (*count).wrapping_add(1);
}

/// parse the significant digits into a big integer
#[inline]
pub unsafe fn parse_mantissa_u16(
    result: *mut bigint,
    num: *mut parsed_number_string_t<u16>,
    max_digits: usize,
    digits: *mut usize,
) {
    // try to minimize the number of big integer and scalar multiplication.
    // therefore, try to parse 8 digits at a time, and multiply by the largest
    // scalar value (9 or 19 digits) for each step.
    let mut counter: usize = 0;
    *digits = 0;
    let mut value: usize = 0;
    let step: usize = 19;
    // process all integer digits.
    let mut p = (*num).integer.ptr;
    let mut pend = p.add((*num).integer.len());
    skip_zeros_u16(&raw mut p, pend);
    // process all digits, in increments of step per loop
    while p != pend {
        while __Cr_distance_T_T_73_8171f::<u16>(p, pend) >= 8
            && step.wrapping_sub(counter) >= 8
            && max_digits.wrapping_sub(*digits) >= 8
        {
            parse_eight_digits_u16(&raw mut p, &raw mut value, &raw mut counter, digits);
        }
        while counter < step && p != pend && *digits < max_digits {
            parse_one_digit_u16(&raw mut p, &raw mut value, &raw mut counter, digits);
        }
        if *digits == max_digits {
            // add the temporary value, then check if we've truncated any digits
            add_native(result, *(powers_of_ten_uint64.p() as *const usize).add(counter), value);
            let mut truncated = is_truncated_u16_u16_ptr(p, pend);
            if !(*num).fraction.ptr.is_null() {
                truncated |= is_truncated_u16((*num).fraction);
            }
            if truncated {
                round_up_bigint(result, digits);
            }
            return;
        } else {
            add_native(result, *(powers_of_ten_uint64.p() as *const usize).add(counter), value);
            counter = 0;
            value = 0;
        }
    }
    // add our fraction digits, if they're available.
    if !(*num).fraction.ptr.is_null() {
        p = (*num).fraction.ptr;
        pend = p.add((*num).fraction.len());
        if *digits == 0 {
            skip_zeros_u16(&raw mut p, pend);
        }
        // process all digits, in increments of step per loop
        while p != pend {
            while __Cr_distance_T_T_73_8171f::<u16>(p, pend) >= 8
                && step.wrapping_sub(counter) >= 8
                && max_digits.wrapping_sub(*digits) >= 8
            {
                parse_eight_digits_u16(&raw mut p, &raw mut value, &raw mut counter, digits);
            }
            while counter < step && p != pend && *digits < max_digits {
                parse_one_digit_u16(&raw mut p, &raw mut value, &raw mut counter, digits);
            }
            if *digits == max_digits {
                // add the temporary value, then check if we've truncated any digits
                add_native(result, *(powers_of_ten_uint64.p() as *const usize).add(counter), value);
                let mut truncated = is_truncated_u16_u16_ptr(p, pend);
                if truncated {
                    round_up_bigint(result, digits);
                }
                return;
            } else {
                add_native(result, *(powers_of_ten_uint64.p() as *const usize).add(counter), value);
                counter = 0;
                value = 0;
            }
        }
    }
}

#[inline]
pub unsafe fn parse_mantissa_i8(
    result: *mut bigint,
    num: *mut parsed_number_string_t<i8>,
    max_digits: usize,
    digits: *mut usize,
) {
    // try to minimize the number of big integer and scalar multiplication.
    // therefore, try to parse 8 digits at a time, and multiply by the largest
    // scalar value (9 or 19 digits) for each step.
    let mut counter: usize = 0;
    *digits = 0;
    let mut value: usize = 0;
    let step: usize = 19;
    // process all integer digits.
    let mut p = (*num).integer.ptr;
    let mut pend = p.add((*num).integer.len());
    skip_zeros_i8(&raw mut p, pend);
    // process all digits, in increments of step per loop
    while p != pend {
        while __Cr_distance_T_T_73_8171f::<i8>(p, pend) >= 8
            && step.wrapping_sub(counter) >= 8
            && max_digits.wrapping_sub(*digits) >= 8
        {
            parse_eight_digits_i8(&raw mut p, &raw mut value, &raw mut counter, digits);
        }
        while counter < step && p != pend && *digits < max_digits {
            parse_one_digit_i8(&raw mut p, &raw mut value, &raw mut counter, digits);
        }
        if *digits == max_digits {
            // add the temporary value, then check if we've truncated any digits
            add_native(result, *(powers_of_ten_uint64.p() as *const usize).add(counter), value);
            let mut truncated = is_truncated_i8_i8_ptr(p, pend);
            if !(*num).fraction.ptr.is_null() {
                truncated |= is_truncated_i8((*num).fraction);
            }
            if truncated {
                round_up_bigint(result, digits);
            }
            return;
        } else {
            add_native(result, *(powers_of_ten_uint64.p() as *const usize).add(counter), value);
            counter = 0;
            value = 0;
        }
    }
    // add our fraction digits, if they're available.
    if !(*num).fraction.ptr.is_null() {
        p = (*num).fraction.ptr;
        pend = p.add((*num).fraction.len());
        if *digits == 0 {
            skip_zeros_i8(&raw mut p, pend);
        }
        // process all digits, in increments of step per loop
        while p != pend {
            while __Cr_distance_T_T_73_8171f::<i8>(p, pend) >= 8
                && step.wrapping_sub(counter) >= 8
                && max_digits.wrapping_sub(*digits) >= 8
            {
                parse_eight_digits_i8(&raw mut p, &raw mut value, &raw mut counter, digits);
            }
            while counter < step && p != pend && *digits < max_digits {
                parse_one_digit_i8(&raw mut p, &raw mut value, &raw mut counter, digits);
            }
            if *digits == max_digits {
                // add the temporary value, then check if we've truncated any digits
                add_native(result, *(powers_of_ten_uint64.p() as *const usize).add(counter), value);
                let mut truncated = is_truncated_i8_i8_ptr(p, pend);
                if truncated {
                    round_up_bigint(result, digits);
                }
                return;
            } else {
                add_native(result, *(powers_of_ten_uint64.p() as *const usize).add(counter), value);
                counter = 0;
                value = 0;
            }
        }
    }
}

#[inline]
pub unsafe fn positive_digit_comp_f64(bigmant: *mut bigint, exponent: i32) -> adjusted_mantissa {
    bigint::pow10(bigmant, exponent as u32);
    let mut answer = adjusted_mantissa::new();
    let mut truncated = false;
    answer.mantissa = bigint::hi64(bigmant, &raw mut truncated);
    let bias = binary_format_f64::mantissa_explicit_bits().wrapping_sub(binary_format_f64::minimum_exponent());
    answer.power2 = bigint::bit_length(bigmant).wrapping_sub(64).wrapping_add(bias);
    fast_float_round_f64_Lambda_adjusted_mantissa_ref_Lambda_105_f07e7(
        &raw mut answer,
        positive_digit_comp_f64_Lambda { truncated },
    );
    answer
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct positive_digit_comp_f64_Lambda {
    pub truncated: bool,
}

impl positive_digit_comp_f64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *mut adjusted_mantissa, shift: i32) {
        fast_float_round_nearest_tie_even_Lambda_adjusted_mantissa_ref_i32_Lambda_140_0f9c7(
            a,
            shift,
            positive_digit_comp_f64_Lambda_call_Lambda { truncated: (*this).truncated },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct positive_digit_comp_f64_Lambda_call_Lambda {
    pub truncated: bool,
}

impl positive_digit_comp_f64_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, is_odd: bool, is_halfway: bool, is_above: bool) -> bool {
        is_above || (is_halfway && (*this).truncated) || (is_odd && is_halfway)
    }
}

/// the scaling here is quite simple: we have, for the real digits `m * 10^e`,
/// and for the theoretical digits `n * 2^f`. Since `e` is always negative,
/// to scale them identically, we do `n * 2^f * 5^-f`, so we now have `m * 2^e`.
/// we then need to scale by `2^(f- e)`, and then the two significant digits
/// are of the same magnitude.
#[inline]
pub unsafe fn negative_digit_comp_f64(bigmant: *mut bigint, am: adjusted_mantissa, exponent: i32) -> adjusted_mantissa {
    let real_digits = bigmant;
    let real_exp = exponent;
    // get the value of `b`, rounded down, and get a bigint representation of b+h
    let mut am_b = am;
    // gcc7 buf: use a lambda to remove the noexcept qualifier bug with
    // -Wnoexcept-type.
    fast_float_round_f64_Lambda_adjusted_mantissa_ref_Lambda_105_68dbd(
        &raw mut am_b,
        negative_digit_comp_f64_Lambda_374 { _empty: 0 },
    );
    let mut b = 0.0f64;
    to_float_f64(false, am_b, &raw mut b);
    let theor = to_extended_halfway_f64(b);
    rt::local!(theor_digits, bigint);
    bigint::ctor_usize(theor_digits, theor.mantissa);
    let theor_exp = theor.power2;
    // scale real digits and theor digits to be same power.
    let pow2_exp = theor_exp.wrapping_sub(real_exp);
    let pow5_exp = real_exp.wrapping_neg() as u32;
    if pow5_exp != 0 {
        bigint::pow5(theor_digits, pow5_exp);
    }
    if pow2_exp > 0 {
        bigint::pow2(theor_digits, pow2_exp as u32);
    } else if pow2_exp < 0 {
        bigint::pow2(real_digits, pow2_exp.wrapping_neg() as u32);
    }
    // compare digits, and use it to direct rounding
    let ord = bigint::compare(real_digits, theor_digits);
    let mut answer = am;
    fast_float_round_f64_Lambda_adjusted_mantissa_ref_Lambda_105_4664f(
        &raw mut answer,
        negative_digit_comp_f64_Lambda_396 { ord },
    );
    answer
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct negative_digit_comp_f64_Lambda_374 {
    pub _empty: u8,
}

impl negative_digit_comp_f64_Lambda_374 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *mut adjusted_mantissa, shift: i32) { round_down(a, shift); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct negative_digit_comp_f64_Lambda_396 {
    pub ord: i32,
}

impl negative_digit_comp_f64_Lambda_396 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *mut adjusted_mantissa, shift: i32) {
        fast_float_round_nearest_tie_even_Lambda_adjusted_mantissa_ref_i32_Lambda_140_0e6dd(
            a,
            shift,
            negative_digit_comp_f64_Lambda_call_Lambda { ord: (*this).ord },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct negative_digit_comp_f64_Lambda_call_Lambda {
    pub ord: i32,
}

impl negative_digit_comp_f64_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, is_odd: bool, unused_: bool, __: bool) -> bool {
        if (*this).ord > 0 {
            true
        } else if (*this).ord < 0 {
            false
        } else {
            is_odd
        }
    }
}

/// parse the significant digits as a big integer to unambiguously round
/// the significant digits. here, we are trying to determine how to round
/// an extended float representation close to `b+h`, halfway between `b`
/// (the float rounded-down) and `b+u`, the next positive float. this
/// algorithm is always correct, and uses one of two approaches. when
/// the exponent is positive relative to the significant digits (such as
/// 1234), we create a big-integer representation, get the high 64-bits,
/// determine if any lower bits are truncated, and use that to direct
/// rounding. in case of a negative exponent relative to the significant
/// digits (such as 1.2345), we create a theoretical representation of
/// `b` as a big-integer type, scaled to the same binary exponent as
/// the actual digits. we then compare the big integer representations
/// of both, and use that to direct rounding.
#[inline]
pub unsafe fn digit_comp_f64_u16(
    num: *mut parsed_number_string_t<u16>,
    mut am: adjusted_mantissa,
) -> adjusted_mantissa {
    // remove the invalid exponent bias
    am.power2 = am.power2.wrapping_sub(invalid_am_bias);
    let sci_exp = scientific_exponent((*num).mantissa, (*num).exponent as i32);
    let max_digits = binary_format_f64::max_digits();
    let mut digits: usize = 0;
    rt::local!(bigmant, bigint);
    bigint::ctor(bigmant);
    parse_mantissa_u16(bigmant, num, max_digits, &raw mut digits);
    // can't underflow, since digits is at most max_digits.
    let exponent = sci_exp.wrapping_add(1).wrapping_sub(digits as i32);
    if exponent >= 0 {
        positive_digit_comp_f64(bigmant, exponent)
    } else {
        negative_digit_comp_f64(bigmant, am, exponent)
    }
}

#[inline]
pub unsafe fn digit_comp_f64_i8(num: *mut parsed_number_string_t<i8>, mut am: adjusted_mantissa) -> adjusted_mantissa {
    // remove the invalid exponent bias
    am.power2 = am.power2.wrapping_sub(invalid_am_bias);
    let sci_exp = scientific_exponent((*num).mantissa, (*num).exponent as i32);
    let max_digits = binary_format_f64::max_digits();
    let mut digits: usize = 0;
    rt::local!(bigmant, bigint);
    bigint::ctor(bigmant);
    parse_mantissa_i8(bigmant, num, max_digits, &raw mut digits);
    // can't underflow, since digits is at most max_digits.
    let exponent = sci_exp.wrapping_add(1).wrapping_sub(digits as i32);
    if exponent >= 0 {
        positive_digit_comp_f64(bigmant, exponent)
    } else {
        negative_digit_comp_f64(bigmant, am, exponent)
    }
}
