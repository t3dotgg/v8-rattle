//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// 128-bit accurate path for double-precision pow(x, y).
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/pow_accurate_128.h
use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::countl_zero_usize;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::FPBits_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat, quick_add_128, quick_mul_128};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::except_value_utils::{set_overflow_f64, set_underflow_f64};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::x86_64::nearest_integer::nearest_integer;
use crate::third_party::llvm_libc::src::src::__support::big_int::{BigInt, op_and, op_le, op_lt};
use crate::third_party::llvm_libc::src::src::__support::frac128::Frac128;
use crate::third_party::llvm_libc::src::src::__support::frac256::Frac256;
use crate::third_party::llvm_libc::src::src::__support::frac64::Frac64;
use crate::third_party::llvm_libc::src::src::__support::math::pow_accurate_256::{
    EXP2_MID_FRAC256, LOG2_RD_FRAC256, pow_accurate_256,
};
use crate::third_party::llvm_libc::src::src::__support::math::pow_utils::is_exact_rounding_boundary;
use crate::third_party::llvm_libc::src::src::__support::sign::{Sign, op_eq};

pub static LOG2_POLY_128: rt::Const<[Frac128; 16]> = rt::Const::new([
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [16087983116920987460, 6653256548922161245] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [17267363595315269538, 3326628274461080622] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [11511575730210523894, 2217752182974053748] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [8633681797657934058, 1663314137230540311] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [3217596547604131232, 1330651309784432249] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [5755787790578307579, 1108876091487026874] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [12846816878427243165, 950465221274594463] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [13547887816652905840, 831657068615270155] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [10211632307288800589, 739250727658017894] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [8797817837878937746, 665325654892216102] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [18105572429540303004, 604841504448122781] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [14569801658285975344, 554438045744172971] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [12709077701982019038, 511788954031402327] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [5385101861135470321, 475232599477892907] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [9675836515094848377, 443653826911306622] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [2681385757877819696, 415928610770448575] } } },
]);

#[inline]
pub unsafe fn log2_f128(x_e: i32, idx_x: u32, dx: f64) -> DyadicFloat<128, 2> {
    if dx == 0.0 {
        let log2_m = Frac256::to_frac128((LOG2_RD_FRAC256.p() as *const Frac256).offset(idx_x as isize));
        rt::local!(m_df, DyadicFloat<128, 2>);
        DyadicFloat::<128, 2>::ctor_Sign_i32_BigInt_128_0_ref(m_df, Sign::POS, -127, log2_m.base);
        return quick_add_128(
            {
                rt::local!(v_1, DyadicFloat<128, 2>);
                DyadicFloat::<128, 2>::fputil_ctor_f64_0_f64_115_6b3a0(v_1, x_e as f64);
                *v_1
            },
            *m_df,
        );
    }
    let abs_dx: f64 = if dx < 0.0 { -dx } else { dx };
    let bits = FPBits_f64::new_f64_0(abs_dx);
    // Append hidden bit.
    let mant = bits.base.get_mantissa() | (1 << 52);
    let shift: i32 = 127i32.wrapping_add(bits.base.get_exponent()).wrapping_sub(52);
    let mut y = rt::room!(Frac128);
    {
        let mut t_2 = rt::room!(BigInt<128, 2>);
        if shift >= 0 {
            BigInt::<128, 2>::ctor_usize::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut t_2, mant);
            y = Frac128::new(t_2.__llvm_libc_cr_op_shl_usize_const_1f221(shift as usize).val);
        } else {
            Frac128::ctor(&raw mut y, 0);
        }
    }
    // Evaluate log2(1 + dx) using Horner scheme in 2 stages:
    // - Degree 8-15: 64-bit precision evaluation.
    // - Degree 0-7: 128-bit precision evaluation.
    //
    // Since y = |dx| <= 2^-7, truncation errors at degree k is bounded by:
    //   y^k <= 2^(-7k).
    //
    // Step 1: 64-bit evaluation, with truncation error at degree 8 is bounded by:
    //   2^-63 * y^8 <= 2^-119.
    let y64 = Frac128::to_frac64(&raw const y);
    let mut p64 = Frac128::to_frac64(&raw const (*LOG2_POLY_128.p())[15]);
    if dx >= 0.0 {
        let mut k: i32 = 14;
        while k >= 8 {
            p64 = Frac64::op_sub(
                &Frac128::to_frac64((LOG2_POLY_128.p() as *const Frac128).offset(k as isize)),
                Frac64::op_shl(&Frac64::op_mul(&raw const p64, y64), 1),
            );
            k = k.wrapping_sub(1);
        }
    } else {
        let mut k: i32 = 14;
        while k >= 8 {
            p64 = Frac64::op_add(
                &Frac128::to_frac64((LOG2_POLY_128.p() as *const Frac128).offset(k as isize)),
                Frac64::op_shl(&Frac64::op_mul(&raw const p64, y64), 1),
            );
            k = k.wrapping_sub(1);
        }
    }
    // Step 2: 128-bit evaluation.
    rt::local!(p, Frac128);
    Frac128::ctor_usize_array_ref(p, &[0, *array::<1>::op_index(&raw mut p64.base.val, 0)]);
    if dx >= 0.0 {
        let mut k: i32 = 7;
        while k >= 0 {
            let a_4 = Frac128::op_mul(p, y).op_shl(1);
            *p = (*(LOG2_POLY_128.p() as *const Frac128).offset(k as isize)).op_sub(a_4);
            k = k.wrapping_sub(1);
        }
    } else {
        let mut k: i32 = 7;
        while k >= 0 {
            let a_6 = Frac128::op_mul(p, y).op_shl(1);
            *p = (*(LOG2_POLY_128.p() as *const Frac128).offset(k as isize)).op_add(a_6);
            k = k.wrapping_sub(1);
        }
    }
    // log2(1 + dx) = 2 * y * P(y):
    let log2_1p = Frac128::op_mul(&raw const y, *p).op_shl(2);
    let log2_rd = Frac256::to_frac128((LOG2_RD_FRAC256.p() as *const Frac256).offset(idx_x as isize));
    let log2_m: Frac128 = if dx >= 0.0 { log2_rd.op_add(log2_1p) } else { log2_rd.op_sub(log2_1p) };
    rt::local!(m_df, DyadicFloat<128, 2>);
    DyadicFloat::<128, 2>::ctor_Sign_i32_BigInt_128_0_ref(m_df, Sign::POS, -127, log2_m.base);
    quick_add_128(
        {
            rt::local!(v_7, DyadicFloat<128, 2>);
            DyadicFloat::<128, 2>::fputil_ctor_f64_0_f64_115_6b3a0(v_7, x_e as f64);
            *v_7
        },
        *m_df,
    )
}

pub static EXP2_POLY_128: rt::Const<[Frac128; 12]> = rt::Const::new([
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [16497206380264520536, 6393154322601327829] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [8004779377570308043, 2215698446797868712] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [14765571098580713838, 511935043789664226] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [11298333046050978368, 88711583058159474] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [2369736547455390950, 12298036735954530] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [15839936851986134198, 1420724914991585] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [1880698652460965802, 140681638453955] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [1296330955987610357, 12189135131364] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [8539169447405214715, 938762738863] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [1735056126101787400, 65070074566] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [12672489777372944340, 4100285392] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [8856071019726161392, 236839971] } } },
]);

#[inline]
pub unsafe fn exp2_f128(z: *const DyadicFloat<128, 2>) -> DyadicFloat<128, 2> {
    let z_d = DyadicFloat::<128, 2>::fputil_to_f64_f64_void_const_496_c8e2d(z);
    let z_scaled = z_d * 64.0;
    let kd = nearest_integer(z_scaled);
    let k: i32 = rt::f64_to_i32(kd);
    let mut hi = k >> 6;
    let idx = (k & 0x3f) as u32;
    rt::local!(kd_f128, DyadicFloat<128, 2>);
    DyadicFloat::<128, 2>::fputil_ctor_f64_0_f64_115_6b3a0(kd_f128, kd * 0.015625);
    let lo = quick_add_128(*z, DyadicFloat::<128, 2>::fputil_op_neg_const_a8089(kd_f128));
    let m = Frac256::to_frac128((EXP2_MID_FRAC256.p() as *const Frac256).offset(idx as isize));
    if BigInt::<128, 2>::is_zero(&raw const lo.mantissa) {
        return {
            rt::local!(v_1, DyadicFloat<128, 2>);
            DyadicFloat::<128, 2>::ctor_Sign_i32_BigInt_128_0_ref(v_1, Sign::POS, hi.wrapping_sub(127), m.base);
            *v_1
        };
    }
    let lo_is_neg = op_eq(lo.sign, Sign::NEG);
    let shift: i32 = (-127i32).wrapping_sub(lo.exponent);
    let mut u = rt::room!(Frac128);
    if shift < 128 {
        u = Frac128::new(lo.mantissa.__llvm_libc_cr_op_shr_usize_const_e7c8a(shift as usize).val);
    } else {
        Frac128::ctor(&raw mut u, 0);
    }
    // Evaluate 2^lo - 1 = lo * P(lo) using Horner scheme in 2 stages:
    // - Degree 7-11: 64-bit precision evaluation.
    // - Degree 0-6: 128-bit precision evaluation.
    //
    // Since u = |lo| <= 2^-7, truncation errors at degree i is bounded by:
    //   u^i <= 2^(-7i).
    //
    // Step 1: 64-bit evaluation, with truncation error at degree 7 is bounded by:
    //   2^-63 * u^7 <= 2^-112.
    let u64_ = Frac128::to_frac64(&raw const u);
    let mut p64 = Frac128::to_frac64(&raw const (*EXP2_POLY_128.p())[11]);
    if lo_is_neg {
        let mut i: i32 = 10;
        while i >= 7 {
            p64 = Frac64::op_sub(
                &Frac128::to_frac64((EXP2_POLY_128.p() as *const Frac128).offset(i as isize)),
                Frac64::op_shl(&Frac64::op_mul(&raw const p64, u64_), 1),
            );
            i = i.wrapping_sub(1);
        }
    } else {
        let mut i: i32 = 10;
        while i >= 7 {
            p64 = Frac64::op_add(
                &Frac128::to_frac64((EXP2_POLY_128.p() as *const Frac128).offset(i as isize)),
                Frac64::op_shl(&Frac64::op_mul(&raw const p64, u64_), 1),
            );
            i = i.wrapping_sub(1);
        }
    }
    // Step 2: 128-bit evaluation.
    rt::local!(p, Frac128);
    Frac128::ctor_usize_array_ref(p, &[0, *array::<1>::op_index(&raw mut p64.base.val, 0)]);
    if lo_is_neg {
        let mut i: i32 = 6;
        while i >= 0 {
            let a_3 = Frac128::op_mul(p, u).op_shl(1);
            *p = (*(EXP2_POLY_128.p() as *const Frac128).offset(i as isize)).op_sub(a_3);
            i = i.wrapping_sub(1);
        }
    } else {
        let mut i: i32 = 6;
        while i >= 0 {
            let a_5 = Frac128::op_mul(p, u).op_shl(1);
            *p = (*(EXP2_POLY_128.p() as *const Frac128).offset(i as isize)).op_add(a_5);
            i = i.wrapping_sub(1);
        }
    }
    // Reconstruction:
    //   t = u * P(u) ~ 2^u - 1 as Frac128
    //   mt = m * t ~ m * (2^u - 1) as Frac128
    //   m_final = m +- mt ~ m * (1 +- t) ~ m * 2^lo
    let t = Frac128::op_mul(&raw const u, *p).op_shl(1);
    let mt = Frac128::op_mul(&raw const m, t).op_shl(1);
    let mut m_final: Frac128 = if lo_is_neg { m.op_sub(mt) } else { m.op_add(mt) };
    if (*array::<2>::op_index(&raw mut m_final.base.val, 1) & (1 << 63)) == 0 {
        m_final = m_final.op_shl(1);
        hi = hi.wrapping_sub(1);
    }
    {
        rt::local!(v_6, DyadicFloat<128, 2>);
        DyadicFloat::<128, 2>::ctor_Sign_i32_BigInt_128_0_ref(v_6, Sign::POS, hi.wrapping_sub(127), m_final.base);
        *v_6
    }
}

#[inline]
pub unsafe fn pow_accurate(x: f64, y: f64, is_neg: bool, x_e: i32, idx_x: u32, dx: f64) -> f64 {
    let out_sign: Sign = if is_neg { Sign::NEG } else { Sign::POS };
    let log2_x = log2_f128(x_e, idx_x, dx);
    rt::local!(y_f128, DyadicFloat<128, 2>);
    DyadicFloat::<128, 2>::fputil_ctor_f64_0_f64_115_6b3a0(y_f128, y);
    let z = quick_mul_128(y_f128, &raw const log2_x);
    // 2^1025 > max normal double.
    let z_d = DyadicFloat::<128, 2>::fputil_to_f64_f64_void_const_496_c8e2d(&raw const z);
    if z_d >= 1025.0 {
        return set_overflow_f64(out_sign);
    }
    // 2^-1076 < min subnormal double.
    if z_d <= -1076.0 {
        return set_underflow_f64(out_sign);
    }
    // For 0 < |z| <= 2^-55, x^y is between 1 - 2^-54 and 1 + 2^-53.
    if !BigInt::<128, 2>::is_zero(&raw const z.mantissa) && z.exponent.wrapping_add(127) <= -55 {
        let mut one: f64 = 0.0;
        rt::store_volatile(&raw mut one, 1.0f64);
        let mut eps: f64 = 0.0;
        rt::store_volatile(
            &raw mut eps,
            if op_eq(z.sign, Sign::NEG) { -7.888609052210118e-31f64 } else { 7.888609052210118e-31f64 },
        );
        let res: f64 = rt::load_volatile(&raw mut one) + rt::load_volatile(&raw mut eps);
        return if is_neg { -res } else { res };
    }
    let mut r = exp2_f128(&raw const z);
    r.sign = out_sign;
    let unbiased_exp = r.exponent.wrapping_add(127);
    if unbiased_exp >= 1024 {
        return set_overflow_f64(out_sign);
    }
    // Check if r is close to a 54-bit rounding boundary (either an exact 53-bit
    // float or a midpoint).
    // For normal numbers, the 54 leading bits occupy bits [127:74] of r.mantissa,
    // leaving shift = 128 - 54 = 74 fractional bits below the boundary.
    // For subnormal numbers (unbiased_exp < -1022), the boundary shifts right.
    let mut shift: i32 = 74;
    if unbiased_exp < -1022 {
        shift = 74i32.wrapping_sub((-1022i32).wrapping_sub(unbiased_exp));
    }
    // Lauter & Lefevre (2009) showed that if x^y is not an exact 54-bit number,
    // the distance to the nearest 54-bit boundary is at least:
    //   |x^y - o_54(x^y)| / x^y >= 2^-114.
    // In r.mantissa, this minimum distance is 2^-114 * 2^127 = 2^13.
    //
    // Since eps_bound >= 2^13, when shift < 14, the maximum possible distance to
    // the nearest boundary, 2^(shift - 1) <= 2^12, is strictly less than
    // eps_bound, making every value a candidate. Checking shift >= 14 also
    // prevents undefined negative shifts for denormals.
    let is_boundary_candidate: bool = if shift >= 14 {
        // Distance from r.mantissa to the nearest multiple of 2^shift:
        let mask: BigInt<128, 2> = {
            let mut t_1 = rt::room!(BigInt<128, 2>);
            rt::local!(t_2, BigInt<128, 2>);
            BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut t_1, 1);
            t_1.__llvm_libc_cr_op_shl_usize_const_1f221(shift as usize)
                .__llvm_libc_cr_op_sub_BigInt_128_0_ref_const_c1813({
                    BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(t_2, 1);
                    t_2
                })
        };
        let rem = op_and::<128, 2, { BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(
            &raw const r.mantissa,
            &raw const mask,
        );
        let half: BigInt<128, 2> = {
            let mut t_3 = rt::room!(BigInt<128, 2>);
            BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut t_3, 1);
            t_3.__llvm_libc_cr_op_shl_usize_const_1f221(shift.wrapping_sub(1) as usize)
        };
        let dist: BigInt<128, 2> = {
            let mut t_4 = rt::room!(BigInt<128, 2>);
            if op_le(&raw const rem, &raw const half) {
                rem
            } else {
                BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut t_4, 1);
                t_4.__llvm_libc_cr_op_shl_usize_const_1f221(shift as usize)
                    .__llvm_libc_cr_op_sub_BigInt_128_0_ref_const_37126(&raw const rem)
            }
        };
        // Evaluation error in r.mantissa is bounded by:
        //   log(2) * |y| * AbsErr(log2_x) * 2^127 + AbsErr(exp2_z)
        //     <= log(2) * 32 * |y| + 2^13
        //     < 32 * |y| + 2^13.
        // For |y| >= 2^59, 32 * |y| >= 2^64, so we cap eps_bound at 2^64 to avoid
        // 64-bit integer overflow.
        let abs_y: f64 = if y < 0.0 { -y } else { y };
        let mut eps_bound: BigInt<128, 2> = {
            let mut t_5 = rt::room!(BigInt<128, 2>);
            BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut t_5, 1);
            t_5.__llvm_libc_cr_op_shl_usize_const_1f221(13)
        };
        if abs_y < 5.764607523034235e17 {
            {
                let mut t_6 = rt::room!(BigInt<128, 2>);
                BigInt::<128, 2>::ctor_usize::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(
                    &raw mut t_6,
                    rt::f64_to_usize(abs_y),
                );
                BigInt::<128, 2>::op_add_assign(&raw mut eps_bound, &t_6.__llvm_libc_cr_op_shl_usize_const_1f221(5));
            }
        } else {
            {
                let mut t_7 = rt::room!(BigInt<128, 2>);
                BigInt::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(&raw mut t_7, 1);
                eps_bound = t_7.__llvm_libc_cr_op_shl_usize_const_1f221(64);
            }
        }
        op_lt(&raw const dist, &raw const eps_bound)
    } else {
        true
    };
    if is_boundary_candidate {
        let mut exact_m: usize = 0;
        let mut exact_exp: i32 = 0;
        if is_exact_rounding_boundary(x, y, &raw mut exact_m, &raw mut exact_exp) {
            let l: i32 = 64i32.wrapping_sub(countl_zero_usize(exact_m));
            rt::local!(exact_f128, DyadicFloat<128, 2>);
            {
                let mut t_8 = rt::room!(BigInt<128, 2>);
                DyadicFloat::<128, 2>::ctor_Sign_i32_BigInt_128_0_ref(
                    exact_f128,
                    r.sign,
                    exact_exp.wrapping_add(l).wrapping_sub(128),
                    (*{
                        BigInt::<128, 2>::ctor_usize::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(
                            &raw mut t_8,
                            exact_m,
                        );
                        &raw mut t_8
                    })
                    .__llvm_libc_cr_op_shl_usize_const_1f221(128i32.wrapping_sub(l) as usize),
                );
            }
            DyadicFloat::<128, 2>::fputil_normalize_9d48a(exact_f128);
            return DyadicFloat::<128, 2>::fputil_to_f64_f64_void_const_496_c8e2d(exact_f128);
        }
        return pow_accurate_256(y, is_neg, x_e, idx_x, dx);
    }
    let res = DyadicFloat::<128, 2>::fputil_to_f64_f64_void_const_496_c8e2d(&raw const r);
    if FPBits_f64::new_f64_0(res).base.base.is_inf() {
        return set_overflow_f64(out_sign);
    }
    res
}
