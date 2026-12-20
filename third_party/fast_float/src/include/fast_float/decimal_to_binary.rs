// From third_party/fast_float/src/include/fast_float/decimal_to_binary.h

use crate::third_party::fast_float::src::include::fast_float::fast_table::{powers, powers_power_of_five_128};
use crate::third_party::fast_float::src::include::fast_float::float_common::{
    adjusted_mantissa, binary_format_f64, full_multiplication, invalid_am_bias, leading_zeroes, value128,
};

/// This will compute or rather approximate w * 5**q and return a pair of 64-bit
/// words approximating the result, with the "high" part corresponding to the
/// most significant bits and the low part corresponding to the least significant
/// bits.
///
#[inline(always)]
pub unsafe fn compute_product_approximation_55(q: isize, w: usize) -> value128 {
    let index: i32 = 2i32.wrapping_mul((q as i32).wrapping_sub(powers::smallest_power_of_five));
    // For small values of q, e.g., q in [0,27], the answer is always exact
    // because The line value128 firstproduct = full_multiplication(w,
    // power_of_five_128[index]); gives the exact answer.
    let mut firstproduct =
        full_multiplication(w, *(powers_power_of_five_128.p() as *const usize).offset(index as isize));
    let precision_mask: usize = 0xFFFFFFFFFFFFFFFF >> 55;
    if (firstproduct.high & precision_mask) == precision_mask {
        // could further guard with  (lower + w < lower)
        // regarding the second product, we only need secondproduct.high, but our
        // expectation is that the compiler will optimize this extra work away if
        // needed.
        let secondproduct = full_multiplication(
            w,
            *(powers_power_of_five_128.p() as *const usize).offset(index.wrapping_add(1) as isize),
        );
        firstproduct.low = firstproduct.low.wrapping_add(secondproduct.high);
        if secondproduct.high > firstproduct.low {
            firstproduct.high = firstproduct.high.wrapping_add(1);
        }
    }
    firstproduct
}

/// *
/// For q in (0,350), we have that
/// f = (((152170 + 65536) * q ) >> 16);
/// is equal to
///  floor(p) + q
/// where
///  p = log(5**q)/log(2) = q * log(5)/log(2)
///
/// For negative values of q in (-400,0), we have that
/// f = (((152170 + 65536) * q ) >> 16);
/// is equal to
///  -ceil(p) + q
/// where
///  p = log(5**-q)/log(2) = -q * log(5)/log(2)
///
/// The shift must floor towards negative infinity, as an arithmetic right
/// shift does, but right-shifting a negative value is implementation-defined
/// before C++20. Biasing the product by 2048 * 65536 keeps the shifted value
/// non-negative without changing the result: the bias is a multiple of 2^16
/// and is removed again after the shift.
#[inline(always)]
pub unsafe fn power(q: i32) -> i32 {
    ((152170i32 + 65536).wrapping_mul(q).wrapping_add(2048 * 65536) >> 16).wrapping_sub(2048).wrapping_add(63)
}

/// create an adjusted mantissa, biased by the invalid power2
/// for significant digits already multiplied by 10 ** q.
#[inline(always)]
pub unsafe fn compute_error_scaled_binary_format_f64(q: isize, w: usize, lz: i32) -> adjusted_mantissa {
    let hilz = (w >> 63) as i32 ^ 1;
    let mut answer = adjusted_mantissa::new();
    answer.mantissa = w.wrapping_shl(hilz as u32);
    let bias = binary_format_f64::mantissa_explicit_bits().wrapping_sub(binary_format_f64::minimum_exponent());
    answer.power2 = power(q as i32)
        .wrapping_add(bias)
        .wrapping_sub(hilz)
        .wrapping_sub(lz)
        .wrapping_sub(62)
        .wrapping_add(invalid_am_bias);
    answer
}

/// w * 10 ** q, without rounding the representation up.
/// the power2 in the exponent will be adjusted by invalid_am_bias.
#[inline(always)]
pub unsafe fn compute_error_binary_format_f64(q: isize, mut w: usize) -> adjusted_mantissa {
    let lz = leading_zeroes(w);
    w = w.wrapping_shl(lz as u32);
    let product = compute_product_approximation_55(q, w);
    compute_error_scaled_binary_format_f64(q, product.high, lz)
}

/// Computers w * 10 ** q.
/// The returned value should be a valid number that simply needs to be
/// packed. However, in some very rare cases, the computation will fail. In such
/// cases, we return an adjusted_mantissa with a negative power of 2: the caller
/// should recompute in such cases.
#[inline(always)]
pub unsafe fn compute_float_binary_format_f64(q: isize, mut w: usize) -> adjusted_mantissa {
    let mut answer = adjusted_mantissa::new();
    if w == 0 || q < binary_format_f64::smallest_power_of_ten() as isize {
        answer.power2 = 0;
        answer.mantissa = 0;
        // result should be zero
        return answer;
    }
    if q > binary_format_f64::largest_power_of_ten() as isize {
        // we want to get infinity:
        answer.power2 = binary_format_f64::infinite_power();
        answer.mantissa = 0;
        return answer;
    }
    // At this point in time q is in [powers::smallest_power_of_five,
    // powers::largest_power_of_five].

    // We want the most significant bit of i to be 1. Shift if needed.
    let lz = leading_zeroes(w);
    w = w.wrapping_shl(lz as u32);
    // The required precision is binary::mantissa_explicit_bits() + 3 because
    // 1. We need the implicit bit
    // 2. We need an extra bit for rounding purposes
    // 3. We might lose a bit due to the "upperbit" routine (result too small,
    // requiring a shift)

    let product = compute_product_approximation_55(q, w);
    // The computed 'product' is always sufficient.
    // Mathematical proof:
    // Noble Mushtak and Daniel Lemire, Fast Number Parsing Without Fallback (to
    // appear) See script/mushtak_lemire.py

    // The "compute_product_approximation" function can be slightly slower than a
    // branchless approach: value128 product = compute_product(q, w); but in
    // practice, we can win big with the compute_product_approximation if its
    // additional branch is easily predicted. Which is best is data specific.
    let upperbit = (product.high >> 63) as i32;
    let shift = upperbit.wrapping_add(64).wrapping_sub(binary_format_f64::mantissa_explicit_bits()).wrapping_sub(3);
    answer.mantissa = product.high.wrapping_shr(shift as u32);
    answer.power2 =
        power(q as i32).wrapping_add(upperbit).wrapping_sub(lz).wrapping_sub(binary_format_f64::minimum_exponent());
    if answer.power2 <= 0 {
        // we have a subnormal?
        // Here have that answer.power2 <= 0 so -answer.power2 >= 0
        if answer.power2.wrapping_neg().wrapping_add(1) >= 64 {
            // if we have more than 64 bits below the minimum exponent, you
            // have a zero for sure.
            answer.power2 = 0;
            answer.mantissa = 0;
            // result should be zero
            return answer;
        }
        // next line is safe because -answer.power2 + 1 < 64
        let subnormal_shift = answer.power2.wrapping_neg().wrapping_add(1);
        answer.mantissa = answer.mantissa.wrapping_shr(subnormal_shift as u32);
        // A subnormal result can also fall exactly between two floats. With at
        // most 19 digits this never happens for float and double, but it does for
        // std::float16_t (e.g., 2^-25 = 298023223876953125e-25), so we apply the
        // same round-to-even test as in the normal case below.
        // See script/format_parameters.py.
        if binary_format_f64::subnormal_ties_possible()
            && product.low <= 1
            && q >= binary_format_f64::min_exponent_round_to_even() as isize
            && q <= binary_format_f64::max_exponent_round_to_even() as isize
            && (answer.mantissa & 3) == 1
        {
            if answer.mantissa.wrapping_shl(subnormal_shift as u32).wrapping_shl(shift as u32) == product.high {
                answer.mantissa &= !1; // flip it so that we do not round up
            }
        }
        answer.mantissa = answer.mantissa.wrapping_add(answer.mantissa & 1); // round up
        answer.mantissa >>= 1;
        // There is a weird scenario where we don't have a subnormal but just.
        // Suppose we start with 2.2250738585072013e-308, we end up
        // with 0x3fffffffffffff x 2^-1023-53 which is technically subnormal
        // whereas 0x40000000000000 x 2^-1023-53  is normal. Now, we need to round
        // up 0x3fffffffffffff x 2^-1023-53  and once we do, we are no longer
        // subnormal, but we can only know this after rounding.
        // So we only declare a subnormal if we are smaller than the threshold.
        answer.power2 = if answer.mantissa < 1usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32) {
            0
        } else {
            1
        };
        return answer;
    }
    // usually, we round *up*, but if we fall right in between and and we have an
    // even basis, we need to round down
    // We are only concerned with the cases where 5**q fits in single 64-bit word.
    if product.low <= 1
        && q >= binary_format_f64::min_exponent_round_to_even() as isize
        && q <= binary_format_f64::max_exponent_round_to_even() as isize
        && (answer.mantissa & 3) == 1
    {
        // we may fall between two floats!
        // To be in-between two floats we need that in doing
        //   answer.mantissa = product.high >> (upperbit + 64 -
        //   binary::mantissa_explicit_bits() - 3);
        // ... we dropped out only zeroes. But if this happened, then we can go
        // back!!!
        if answer.mantissa.wrapping_shl(shift as u32) == product.high {
            answer.mantissa &= !1; // flip it so that we do not round up
        }
    }
    answer.mantissa = answer.mantissa.wrapping_add(answer.mantissa & 1); // round up
    answer.mantissa >>= 1;
    // Both fix-ups below are rare. They are marked unlikely so that clang keeps
    // them as branches instead of folding them into conditional moves that
    // every conversion pays for.

    if answer.mantissa >= 2usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32) {
        answer.mantissa = 1usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32);
        answer.power2 = answer.power2.wrapping_add(1); // undo previous addition
    }
    answer.mantissa &= !1usize.wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32);
    if answer.power2 >= binary_format_f64::infinite_power() {
        // infinity
        answer.power2 = binary_format_f64::infinite_power();
        answer.mantissa = 0;
    }
    answer
}
