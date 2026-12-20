//===-- Implementation header for erff --------------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/cbrt.h

use crate::third_party::llvm_libc::src::src::__support::FPUtil::FEnvImpl::clear_except_if_required;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits_f64, FPLayout_2, FPRepSem_2_FPBits_f64, FPStorage_2,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::PolyEval::polyeval_f64_f64_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{
    exact_add_1_f64, exact_mult_f64_27, quick_mult_f64,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{
    DyadicFloat_128, quick_add_128, quick_mul_128,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::big_int::{BigInt_128_0, op_and, op_and_assign, op_ge, op_lt};
use crate::third_party::llvm_libc::src::src::__support::integer_literals::lit_u128;
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

#[inline]
pub unsafe fn initial_approximation(x: f64) -> f64 {
    let x_sq: f64 = x * x;
    let c0 = multiply_add(x, (*initial_approximation_COEFFS.p())[1], (*initial_approximation_COEFFS.p())[0]);
    let c1 = multiply_add(x, (*initial_approximation_COEFFS.p())[3], (*initial_approximation_COEFFS.p())[2]);
    let c2 = multiply_add(x, (*initial_approximation_COEFFS.p())[5], (*initial_approximation_COEFFS.p())[4]);
    let c3 = multiply_add(x, (*initial_approximation_COEFFS.p())[7], (*initial_approximation_COEFFS.p())[6]);
    let x_4: f64 = x_sq * x_sq;
    let d0 = multiply_add(x_sq, c1, c0);
    let d1 = multiply_add(x_sq, c3, c2);
    multiply_add(x_4, d1, d0)
}

pub static initial_approximation_COEFFS: rt::Const<[f64; 8]> = rt::Const::new([
    3.471273287514779,
    -6.830810247982458,
    8.92351619384915,
    -7.471540905640615,
    4.0208001193431615,
    -1.3494228382831837,
    0.2575661358537974,
    -0.021382296276922758,
]);

#[inline]
pub unsafe fn get_error(x_3: NumberPair_f64, a_sq: NumberPair_f64) -> f64 {
    multiply_add(x_3.hi, a_sq.hi, -1.0) + multiply_add(x_3.lo, a_sq.hi, x_3.hi * a_sq.lo)
}

#[inline]
pub unsafe fn cbrt(mut x: f64) -> f64 {
    let x_abs: usize = FPBits_f64::new_f64_0(x).base.abs().base.uintval();
    let mut exp_bias_correction: u32 = 682;
    if expects_bool_condition_bool(
        x_abs < FPRepSem_2_FPBits_f64::min_normal(Sign::POS).base.uintval()
            || x_abs >= FPRepSem_2_FPBits_f64::inf(Sign::POS).base.uintval(),
    ) {
        if x == 0.0 || x_abs >= FPRepSem_2_FPBits_f64::inf(Sign::POS).base.uintval() {
            // x is 0, Inf, or NaN.
            // Make sure it works for FTZ/DAZ modes.
            return x + x;
        }
        // x is non-zero denormal number.
        // Normalize x.
        x *= 1.152921504606847e18;
        exp_bias_correction = exp_bias_correction.wrapping_sub(20);
    }
    let x_bits = FPBits_f64::new_f64_0(x);
    // When using biased exponent of x in double precision,
    //   x_e = real_exponent_of_x + 1023
    // Then:
    //   x_e / 3 = real_exponent_of_x / 3 + 1023/3
    //           = real_exponent_of_x / 3 + 341
    // So to make it the correct biased exponent of x^(1/3), we add
    //   1023 - 341 = 682
    // to the quotient x_e / 3.
    let x_e = x_bits.base.get_biased_exponent() as u32;
    let out_e: u32 = (x_e / 3).wrapping_add(exp_bias_correction);
    let shift_e: u32 = x_e % 3;
    // Set x_r = 1.mantissa
    let x_r = FPBits_f64::get_val(&FPBits_f64::new_usize_0(
        x_bits.base.get_mantissa() | ((FPStorage_2::EXP_BIAS as usize) << FPLayout_2::FRACTION_LEN),
    ));
    // Set a = (-1)^x_sign * 2^(x_e % 3) * (1.mantissa)
    let mut a_bits: usize = x_bits.base.uintval() & 0x800F_FFFF_FFFF_FFFF;
    a_bits |=
        (shift_e.wrapping_add(FPStorage_2::EXP_BIAS as u32) as usize).wrapping_shl(FPLayout_2::FRACTION_LEN as u32);
    let a = FPBits_f64::get_val(&FPBits_f64::new_usize_0(a_bits));
    // Initial approximation of x_r^(-2/3).
    let p = initial_approximation(x_r);
    // Look up for 2^(-2*n/3) used for first approximation step.
    // x0 is an initial approximation of a^(-2/3) for 1 <= |a| < 8.
    // Relative error: < 1.16 * 2^(-21).
    let x0: f64 = *(cbrt_EXP2_M2_OVER_3.p() as *const f64).offset(shift_e as isize) * p;
    // First iteration in double precision.
    let a_sq = exact_mult_f64_27(a, a);
    // h0 = x0^3 * a^2 - 1
    let x0_sq = exact_mult_f64_27(x0, x0);
    let x0_3 = quick_mult_f64(x0, x0_sq);
    let h0 = get_error(x0_3, a_sq);
    let REL_ERROR: f64 = 4.440892098500626e-16;
    // Taylor polynomial of (1 + h)^(-1/3):
    //   (1 + h)^(-1/3) = 1 - h/3 + 2 h^2 / 9 - 14 h^3 / 81 + ...
    // e0 = -14 * h^2 / 81 + 2 * h / 9 - 1/3 - relative_error.
    let e0 = polyeval_f64_f64_f64(h0, (*cbrt_ERR_COEFFS.p())[0], (*cbrt_ERR_COEFFS.p())[1], (*cbrt_ERR_COEFFS.p())[2]);
    let x0_h0: f64 = x0 * h0;
    // x1 = x0 (1 - h0/3 + 2 h0^2 / 9 - 14 h0^3 / 81)
    // x1 approximate a^(-2/3) with relative errors bounded by:
    //   | x1 / a^(-2/3) - 1 | < (34/243) h0^4 < h0 * REL_ERROR
    let x1_dd = NumberPair_f64 { lo: x0_h0 * e0, hi: x0 };
    // r1 = x1 * a ~ a^(-2/3) * a = a^(1/3).
    let r1 = quick_mult_f64(a, x1_dd);
    // Lambda function to update the exponent of the result.
    let update_exponent = cbrt_Lambda { out_e };
    // Accurate checks and passes.
    let r1_lower: f64 = r1.hi + r1.lo;
    let r1_upper: f64 = r1.hi + multiply_add(x0_h0, 2.0 * REL_ERROR * a, r1.lo);
    // Ziv's accuracy test.
    if expects_bool_condition_bool(r1_upper == r1_lower) {
        // Test for exact outputs.
        // Check if lower (52 - 17 = 35) bits are 0's.
        if expects_bool_condition_bool((FPBits_f64::new_f64_0(r1_lower).base.uintval() & 0x0000_0007_FFFF_FFFF) == 0) {
            let r1_err: f64 = r1_lower - r1.hi - r1.lo;
            if FPBits_f64::get_val(&FPBits_f64::new_f64_0(r1_err).base.abs()) < 5.902958103587057e20 {
                clear_except_if_required(0x20);
            }
        }
        return cbrt_Lambda::call(&raw const update_exponent, r1_lower);
    }
    // Accuracy test failed, perform another Newton iteration.
    let x1: f64 = x1_dd.hi + (e0 + REL_ERROR) * x0_h0;
    // Second iteration in double-double precision.
    // h1 = x1^3 * a^2 - 1.
    let x1_sq = exact_mult_f64_27(x1, x1);
    let x1_3 = quick_mult_f64(x1, x1_sq);
    let h1 = get_error(x1_3, a_sq);
    // e1 = -x1*h1/3.
    let e1: f64 = h1 * (x1 * -0.3333333333333333);
    // x2 = x1*(1 - h1/3) = x1 + e1 ~ a^(-2/3) with relative errors < 2^-101.
    let x2 = exact_add_1_f64(x1, e1);
    // r2 = a * x2 ~ a * a^(-2/3) = a^(1/3) with relative errors < 2^-100.
    let r2 = quick_mult_f64(a, x2);
    let r2_upper: f64 = r2.hi + multiply_add(a, 1.9721522630525295e-31, r2.lo);
    let r2_lower: f64 = r2.hi + multiply_add(a, -1.9721522630525295e-31, r2.lo);
    // Ziv's accuracy test.
    if expects_bool_condition_bool(r2_upper == r2_lower) {
        return cbrt_Lambda::call(&raw const update_exponent, r2_upper);
    }
    // TODO: Investigate removing float128 and just list exceptional cases.
    // Apply another Newton iteration with ~126-bit accuracy.
    let x2_f128 = quick_add_128(
        {
            let mut v_1 = rt::room!(DyadicFloat_128);
            DyadicFloat_128::ctor_f64_0(&raw mut v_1, x2.hi);
            v_1
        },
        {
            let mut v_2 = rt::room!(DyadicFloat_128);
            DyadicFloat_128::ctor_f64_0(&raw mut v_2, x2.lo);
            v_2
        },
    );
    // x2^3
    let x2_3 = quick_mul_128(&quick_mul_128(&raw const x2_f128, &raw const x2_f128), &raw const x2_f128);
    // a^2
    let a_sq_f128: DyadicFloat_128 = {
        let mut t_3 = rt::room!(DyadicFloat_128);
        let mut t_4 = rt::room!(DyadicFloat_128);
        DyadicFloat_128::ctor_f64_0(&raw mut t_3, a);
        DyadicFloat_128::ctor_f64_0(&raw mut t_4, a);
        quick_mul_128(&raw mut t_3, &raw mut t_4)
    };
    // x2^3 * a^2
    let x2_3_a_sq = quick_mul_128(&raw const x2_3, &raw const a_sq_f128);
    // h2 = x2^3 * a^2 - 1
    let h2_f128 = quick_add_128(x2_3_a_sq, {
        let mut v_5 = rt::room!(DyadicFloat_128);
        DyadicFloat_128::ctor_f64_0(&raw mut v_5, -1.0);
        v_5
    });
    let h2 = DyadicFloat_128::to_f64_f64_void(&raw const h2_f128);
    // t2 = 1 - h2 / 3
    let t2 = quick_add_128(
        {
            let mut v_6 = rt::room!(DyadicFloat_128);
            DyadicFloat_128::ctor_f64_0(&raw mut v_6, 1.0);
            v_6
        },
        {
            let mut v_7 = rt::room!(DyadicFloat_128);
            DyadicFloat_128::ctor_f64_0(&raw mut v_7, h2 * -0.3333333333333333);
            v_7
        },
    );
    // x3 = x2 * (1 - h2 / 3) ~ a^(-2/3)
    let x3 = quick_mul_128(&raw const x2_f128, &raw const t2);
    // r3 = a * x3 ~ a * a^(-2/3) = a^(1/3)
    let mut r3: DyadicFloat_128 = {
        let mut t_8 = rt::room!(DyadicFloat_128);
        DyadicFloat_128::ctor_f64_0(&raw mut t_8, a);
        quick_mul_128(&raw mut t_8, &raw const x3)
    };
    // Check for exact cases:
    let rounding_bits: BigInt_128_0 = {
        let mut t_9 = rt::room!(BigInt_128_0);
        BigInt_128_0::ctor_u128_void(&raw mut t_9, lit_u128(c"0x0000'0000'0000'03FF'FFFF'FFFF'FFFF'FFFF".as_ptr()));
        op_and(&raw const r3.mantissa, &raw mut t_9)
    };
    let mut result = DyadicFloat_128::to_f64_f64_void(&raw const r3);
    if {
        let mut t_10 = rt::room!(BigInt_128_0);
        let mut t_11 = rt::room!(BigInt_128_0);
        BigInt_128_0::ctor_u128_void(&raw mut t_10, lit_u128(c"0x0000'0000'0000'0000'0000'0000'0000'000F".as_ptr()));
        op_lt(&raw const rounding_bits, &raw mut t_10)
            || op_ge(&raw const rounding_bits, {
                BigInt_128_0::ctor_u128_void(
                    &raw mut t_11,
                    lit_u128(c"0x0000'0000'0000'03FF'FFFF'FFFF'FFFF'FFF0".as_ptr()),
                );
                &raw mut t_11
            })
    } {
        // Output is exact.
        {
            let mut t_12 = rt::room!(BigInt_128_0);
            BigInt_128_0::ctor_u128_void(
                &raw mut t_12,
                lit_u128(c"0xFFFF'FFFF'FFFF'FFFF'FFFF'FFFF'FFFF'FFF0".as_ptr()),
            );
            op_and_assign(&raw mut r3.mantissa, &raw mut t_12)
        };
        if {
            let mut t_13 = rt::room!(BigInt_128_0);
            BigInt_128_0::ctor_u128_void(
                &raw mut t_13,
                lit_u128(c"0x0000'0000'0000'03FF'FFFF'FFFF'FFFF'FFF0".as_ptr()),
            );
            op_ge(&raw const rounding_bits, &raw mut t_13)
        } {
            let mut tmp = rt::room!(DyadicFloat_128);
            {
                let mut t_14 = rt::room!(BigInt_128_0);
                DyadicFloat_128::ctor_Sign(&raw mut tmp, r3.sign, r3.exponent.wrapping_sub(123), *{
                    BigInt_128_0::ctor_u128_void(
                        &raw mut t_14,
                        lit_u128(c"0x8000'0000'0000'0000'0000'0000'0000'0000".as_ptr()),
                    );
                    &raw mut t_14
                });
            }
            let r4 = quick_add_128(r3, tmp);
            result = DyadicFloat_128::to_f64_f64_void(&raw const r4);
        } else {
            result = DyadicFloat_128::to_f64_f64_void(&raw const r3);
        }
        clear_except_if_required(0x20);
    }
    cbrt_Lambda::call(&raw const update_exponent, result)
}

// Look up for 2^(-2*n/3) used for first approximation step.
pub static cbrt_EXP2_M2_OVER_3: rt::Const<[f64; 3]> = rt::Const::new([1.0, 0.6299605249474366, 0.3968502629920499]);

// Taylor polynomial of (1 + h)^(-1/3):
//   (1 + h)^(-1/3) = 1 - h/3 + 2 h^2 / 9 - 14 h^3 / 81 + ...
pub static cbrt_ERR_COEFFS: rt::Const<[f64; 3]> =
    rt::Const::new([-0.33333333333333376, 0.2222222222222222, -0.1728395061728395]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cbrt_Lambda {
    pub out_e: u32,
}

impl cbrt_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, r: f64) -> f64 {
        let r_m: usize = FPBits_f64::new_f64_0(r).base.uintval().wrapping_sub(0x3FF0_0000_0000_0000);
        // Adjust exponent and sign.
        let r_bits: usize = r_m.wrapping_add(((*this).out_e as usize).wrapping_shl(FPLayout_2::FRACTION_LEN as u32));
        FPBits_f64::get_val(&FPBits_f64::new_usize_0(r_bits))
    }
}
