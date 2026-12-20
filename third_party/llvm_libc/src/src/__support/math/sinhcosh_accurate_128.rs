//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// 128-bit accurate paths for double-precision sinh and cosh functions.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/sinhcosh_accurate_128.h
use crate::third_party::llvm_libc::src::src::__support::CPP::array::{array_usize_1, array_usize_2, array_usize_4};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::FPBits_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::DyadicFloat_128;
use crate::third_party::llvm_libc::src::src::__support::big_int::{
    BigInt_128_0, BigInt_192_0, BigInt_256_0, BigInt_64_0, op_or,
};
use crate::third_party::llvm_libc::src::src::__support::frac128::Frac128;
use crate::third_party::llvm_libc::src::src::__support::frac64::Frac64;
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;
use crate::third_party::llvm_libc::src::src::__support::math::exp2_accurate_128::{EXP2_MID_FRAC128, LOG2_E_192};
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

pub static SINH_SMALL_POLY_128: rt::Const<[Frac128; 10]> = rt::Const::new([
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [12297829382473034411, 3074457345618258602] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [2459565876494606613, 153722867280912930] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [58561092297548469, 3660068268593165] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [7430751933743813955, 50834281508238] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [1409133677519956427, 462129831893] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [4857215659729520111, 2962370717] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [4151685678563107033, 14106527] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [4287882630916937081, 51862] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [11878418227792161926, 151] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [6664102495719713035, 0] } } },
]);

#[inline(never)]
pub unsafe fn sinh_small_accurate_128(x: f64) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    let exp_x: i32 = xbits.base.get_exponent();
    // Normalize |x|'s 53-bit mantissa to m_x in [1, 2) with lsb = 2^-63:
    //   |x| = 2^exp_x * m_x.
    let mant_x = ((xbits.base.get_mantissa() as u64 | (1 << 52)) << 11) as usize;
    // Normalized mantissa of |x| and m_x^2:
    //   m_x_frac = m_x / 2            (lsb = 2^-127)
    //   m_x2     = mant_x^2 * 2^-126  (lsb = 2^-126)
    let mut m_x_frac = rt::room!(Frac128);
    Frac128::ctor_usize_array_ref(&raw mut m_x_frac, &[0, mant_x]);
    let m_x2: BigInt_128_0 = {
        let mut t_1 = rt::room!(BigInt_64_0);
        let mut t_2 = rt::room!(BigInt_64_0);
        BigInt_64_0::ctor_usize_void(&raw mut t_1, mant_x);
        BigInt_64_0::ctor_usize_void(&raw mut t_2, mant_x);
        BigInt_64_0::ful_mul_64(&raw mut t_1, &raw mut t_2)
    };
    // Since Frac128(m_x2.val) represents m_x^2 / 4 (lsb = 2^-128) and m_x_frac
    // represents m_x / 2 (lsb = 2^-127), their Frac128 product (>> 128)
    // represents m_x^3 / 8 with lsb = 2^-125:
    let m_x3 = Frac128::op_mul(&Frac128::new(m_x2.val), m_x_frac);
    // Scale m_x^2 by 2^(2 * exp_x) to obtain x^2 = 2^(2 * exp_x) * m_x^2 with
    // lsb = 2^-128. Since exp_x is in [-26, -3], shift = -2 * exp_x - 2 is in
    // [4, 50]:
    let shift = (-2i32).wrapping_mul(exp_x).wrapping_sub(2) as u32;
    let x2_frac: Frac128 = Frac128::new(m_x2.val).op_shr(shift as usize);
    // Evaluate P(x^2) ~ (sinh(x) - x) / x^3 in Horner form:
    let mut p: Frac128 = (*SINH_SMALL_POLY_128.p())[9];
    let mut i: i32 = 8;
    while i >= 0 {
        p = Frac128::op_mul(&raw const p, x2_frac)
            .op_add(*(SINH_SMALL_POLY_128.p() as *const Frac128).offset(i as isize));
        i = i.wrapping_sub(1);
    }
    // Reconstruction of |sinh(x)| = |x| + |x|^3 * P(x^2):
    // Since y_poly = m_x3 * p represents m_x^3 * P(x^2) with lsb = 2^-125,
    // shifting right by shift = -2 * exp_x - 2 aligns:
    //   2^(3 * exp_x) * m_x^3 * P(x^2)
    // to the same scale as m_x_frac (lsb = 2^(exp_x - 127)):
    let y_poly = Frac128::op_mul(&raw const m_x3, p);
    let y_m: Frac128 = y_poly.op_shr(shift as usize);
    // Add |x| and |x|^3 * P(x^2), normalizing on carry out:
    let mut x_m = m_x_frac.base;
    let mut exp_res: i32 = exp_x.wrapping_sub(127);
    if expects_bool_condition_bool(BigInt_128_0::add_overflow(&raw mut x_m, &raw const y_m.base) != 0) {
        {
            let mut t_3 = rt::room!(BigInt_128_0);
            x_m = op_or(
                &x_m.op_shr(1),
                &(*{
                    BigInt_128_0::ctor_i32_void(&raw mut t_3, 1);
                    &raw mut t_3
                })
                .op_shl(127),
            );
        }
        exp_res = exp_res.wrapping_add(1);
    }
    let mut r = rt::room!(DyadicFloat_128);
    DyadicFloat_128::ctor(&raw mut r);
    r.sign = xbits.base.base.base.sign();
    r.exponent = exp_res;
    r.mantissa = x_m;
    DyadicFloat_128::to_f64_f64_void(&raw const r)
}

pub static EXP2_SINH_W_128: rt::Const<[Frac128; 4]> = rt::Const::new([
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [6795682921800767413, 399572145162582989] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [13802182277016007370, 31246035387552] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [1499243619347780330, 733020111] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [13818601324482572928, 8188] } } },
]);

pub static EXP2_SINH_W_LO64: rt::Const<[Frac64; 3]> = rt::Const::new([
    Frac64 { base: BigInt_64_0 { val: array_usize_1 { Data: [984364077666263091] } } },
    Frac64 { base: BigInt_64_0 { val: array_usize_1 { Data: [4198692186953] } } },
    Frac64 { base: BigInt_64_0 { val: array_usize_1 { Data: [12628148] } } },
]);

pub static EXP2_COSH_W_128: rt::Const<[Frac128; 4]> = rt::Const::new([
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [6068472233907763632, 4327536028902087] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [11308067632978160253, 169203916660] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [6849287902327084299, 2646306] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [3171136282556628445, 22] } } },
]);

pub static EXP2_COSH_W_LO64: rt::Const<[Frac64; 3]> = rt::Const::new([
    Frac64 { base: BigInt_64_0 { val: array_usize_1 { Data: [2132216203371232] } } },
    Frac64 { base: BigInt_64_0 { val: array_usize_1 { Data: [7578936826] } } },
    Frac64 { base: BigInt_64_0 { val: array_usize_1 { Data: [19446] } } },
]);

#[inline(never)]
pub unsafe fn exp_pm_accurate_128(x: f64, is_sinh: bool) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    let exp_x: i32 = xbits.base.get_exponent();
    // Normalize |x|'s 53-bit mantissa to [2^63, 2^64):
    let mant_x = ((xbits.base.get_mantissa() as u64 | (1 << 52)) << 11) as usize;
    // 1-limb x 3-limb product for |z| = |x| * log2(e):
    //   mant_x            has lsb = 2^(exp_x - 63)
    //   LOG2_E_192.log2_b has lsb = 2^-191
    //   p = mant_x * LOG2_E_192.log2_b has lsb = 2^(exp_x - 254)
    let mut p: BigInt_256_0 = {
        let mut t_1 = rt::room!(BigInt_64_0);
        BigInt_64_0::ctor_usize_void(&raw mut t_1, mant_x);
        BigInt_192_0::ful_mul_64(&raw const (*LOG2_E_192.p()).log2_b, &raw mut t_1)
    };
    // Nearest-integer range reduction:
    //   k_p = round(|z| * 2^4),  u = |z| - k_p * 2^-4 in [-2^-5, 2^-5]
    //   v   = 32 * |u| in [0, 1) (lsb = 2^-128)
    //   w   = v^2 in [0, 1)      (lsb = 2^-128).
    let mut k_p: i32 = 0;
    let mut u_is_neg: bool = false;
    let mut v = rt::room!(Frac128);
    if expects_bool_condition_bool(exp_x >= -6) {
        // Since p.val[3] has lsb = 2^(exp_x - 62), the 2^-5 bit of |z| is at bit
        // shr = 57 - exp_x (in [48, 63]) of p.val[3]:
        let shr: i32 = 57i32.wrapping_sub(exp_x);
        let k_twice: usize = (*array_usize_4::op_index(&raw mut p.val, 3)).wrapping_shr(shr as u32);
        k_p = (k_twice.wrapping_add(1) >> 1) as i32;
        // Shift p left by shl = 64 - shr = exp_x + 7 (in [1, 16]) so that the top
        // two limbs hold the fractional bits of 32 * (|z| - k_p * 2^-4) with
        // lsb = 2^-128:
        let shl: i32 = exp_x.wrapping_add(7);
        let v_lo: usize = (*array_usize_4::op_index(&raw mut p.val, 2)).wrapping_shl(shl as u32)
            | (*array_usize_4::op_index(&raw mut p.val, 1)).wrapping_shr(shr as u32);
        let v_hi: usize = (*array_usize_4::op_index(&raw mut p.val, 3)).wrapping_shl(shl as u32)
            | (*array_usize_4::op_index(&raw mut p.val, 2)).wrapping_shr(shr as u32);
        let mut u_bits = rt::room!(Frac128);
        Frac128::ctor_usize_array_ref(&raw mut u_bits, &[v_lo, v_hi]);
        // When u < 0 (k_twice is odd), one's-complement negation (~u_bits) gives
        // v = 32 * |u| in [0, 1) to within 2^-128:
        u_is_neg = (k_twice & 1) != 0;
        v = if u_is_neg { Frac128::op_not(&raw const u_bits) } else { u_bits };
    } else {
        // For cosh with exp_x in [-27, -7], |z| < 2^-5 so k_p = 0, u = |z| >= 0,
        // and v = 32 * |z| is obtained by shifting the top 128 bits of p right by
        // (-7 - exp_x):
        let shift_v = (-7i32).wrapping_sub(exp_x) as usize;
        let mut p_hi = rt::room!(Frac128);
        Frac128::ctor_usize_array_ref(
            &raw mut p_hi,
            &[*array_usize_4::op_index(&raw mut p.val, 2), *array_usize_4::op_index(&raw mut p.val, 3)],
        );
        v = p_hi.op_shr(shift_v);
    }
    let w = Frac128::op_mul(&raw const v, v);
    // Decompose k_p = 16 * hi_p + idx_p and k_m = -k_p = 16 * hi_m + idx_m:
    //   (e^|x| -/+ e^-|x|) / 2 = 2^hi_p * (m_p * 2^u -/+ m_m * 2^-u)
    // where:
    //   m_p = 2^(idx_p / 16) / 2                   in [2^-1, 1) (lsb = 2^-127)
    //   m_m = 2^(hi_m - hi_p) * 2^(idx_m / 16) / 2 < 2^-1       (lsb = 2^-127).
    let k_m: i32 = k_p.wrapping_neg();
    let hi_p: i32 = k_p >> 4;
    let idx_p = (k_p & 0x0f) as u32;
    let hi_m: i32 = k_m >> 4;
    let idx_m = (k_m & 0x0f) as u32;
    let m_p: Frac128 = (*(EXP2_MID_FRAC128.p() as *const Frac128).offset(idx_p as isize)).op_shr(1);
    let shift_m = hi_p.wrapping_sub(hi_m).wrapping_add(1) as u32;
    let mut m_m = rt::room!(Frac128);
    Frac128::ctor(&raw mut m_m, 0);
    if expects_bool_condition_bool(shift_m < 128) {
        m_m = (*(EXP2_MID_FRAC128.p() as *const Frac128).offset(idx_m as isize)).op_shr(shift_m as usize);
    }
    // Split 2^(+/- u) = cosh(u * log(2)) +/- sinh(u * log(2)):
    //   m_p * 2^u -/+ m_m * 2^-u
    //     = s * (1 + w * P_even(w)) + sign(u) * d * v * P_odd(w)
    // where s = m_p -/+ m_m and d = m_p +/- m_m are both in (2^-2, 2) with
    // lsb = 2^-127.
    let s: Frac128 = if is_sinh { m_p.op_sub(m_m) } else { m_p.op_add(m_m) };
    let d: Frac128 = if is_sinh { m_p.op_add(m_m) } else { m_p.op_sub(m_m) };
    let d_v = Frac128::op_mul(&raw const d, v);
    let s_w = Frac128::op_mul(&raw const s, w);
    // High-degree Horner steps (k = 6, 5, 4 -> 3) using 64-bit multiplications
    // since the high 64-bit words val[1] of c_4, c_5, c_6 are zero:
    let w_hi = Frac128::to_frac64(&raw const w);
    let mut odd_lo: Frac64 = (*EXP2_SINH_W_LO64.p())[2];
    let mut even_lo: Frac64 = (*EXP2_COSH_W_LO64.p())[2];
    let mut i: i32 = 1;
    while i >= 0 {
        odd_lo = Frac64::op_add(
            &Frac64::op_mul(&raw const odd_lo, w_hi),
            *(EXP2_SINH_W_LO64.p() as *const Frac64).offset(i as isize),
        );
        even_lo = Frac64::op_add(
            &Frac64::op_mul(&raw const even_lo, w_hi),
            *(EXP2_COSH_W_LO64.p() as *const Frac64).offset(i as isize),
        );
        i = i.wrapping_sub(1);
    }
    odd_lo = Frac64::op_add(&Frac64::op_mul(&raw const odd_lo, w_hi), {
        let mut v_2 = rt::room!(Frac64);
        Frac64::ctor(&raw mut v_2, *array_usize_2::op_index_const(&raw const (*EXP2_SINH_W_128.p())[3].base.val, 0));
        v_2
    });
    even_lo = Frac64::op_add(&Frac64::op_mul(&raw const even_lo, w_hi), {
        let mut v_3 = rt::room!(Frac64);
        Frac64::ctor(&raw mut v_3, *array_usize_2::op_index_const(&raw const (*EXP2_COSH_W_128.p())[3].base.val, 0));
        v_3
    });
    // Low-degree Horner steps (k = 2, 1, 0) in 128-bit fixed-point:
    let mut p_odd = rt::room!(Frac128);
    Frac128::ctor_usize_array_ref(
        &raw mut p_odd,
        &[
            *array_usize_1::op_index(&raw mut odd_lo.base.val, 0),
            *array_usize_2::op_index_const(&raw const (*EXP2_SINH_W_128.p())[3].base.val, 1),
        ],
    );
    let mut p_even = rt::room!(Frac128);
    Frac128::ctor_usize_array_ref(
        &raw mut p_even,
        &[
            *array_usize_1::op_index(&raw mut even_lo.base.val, 0),
            *array_usize_2::op_index_const(&raw const (*EXP2_COSH_W_128.p())[3].base.val, 1),
        ],
    );
    let mut i: i32 = 2;
    while i >= 0 {
        p_odd =
            Frac128::op_mul(&raw const p_odd, w).op_add(*(EXP2_SINH_W_128.p() as *const Frac128).offset(i as isize));
        p_even =
            Frac128::op_mul(&raw const p_even, w).op_add(*(EXP2_COSH_W_128.p() as *const Frac128).offset(i as isize));
        i = i.wrapping_sub(1);
    }
    // Reconstruct:
    //   r_m = s + s_w * P_even(w) + sign(u) * d_v * P_odd(w)
    // in (2^-2, 2) with lsb = 2^-127:
    let a_4 = Frac128::op_mul(&raw const s_w, p_even);
    let even_part: Frac128 = s.op_add(a_4);
    let odd_part = Frac128::op_mul(&raw const d_v, p_odd);
    let r_m: Frac128 = if u_is_neg { even_part.op_sub(odd_part) } else { even_part.op_add(odd_part) };
    // Normalize r_m and round 2^hi_p * r_m (with lsb = 2^(hi_p - 127)) to double
    // in the current rounding mode:
    let sign: Sign = if is_sinh { xbits.base.base.base.sign() } else { Sign::POS };
    let mut r = rt::room!(DyadicFloat_128);
    DyadicFloat_128::ctor_Sign(&raw mut r, sign, hi_p.wrapping_sub(127), r_m.base);
    DyadicFloat_128::to_f64_f64_void(&raw const r)
}
