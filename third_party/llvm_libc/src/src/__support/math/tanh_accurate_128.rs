//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// 128-bit accurate paths for double-precision tanh function.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/tanh_accurate_128.h
use crate::third_party::llvm_libc::src::src::__support::CPP::array::{array_usize_1, array_usize_2, array_usize_4};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::FPBits_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::DyadicFloat_128;
use crate::third_party::llvm_libc::src::src::__support::big_int::{BigInt_128_0, BigInt_192_0, BigInt_256_0, BigInt_64_0};
use crate::third_party::llvm_libc::src::src::__support::frac128::Frac128;
use crate::third_party::llvm_libc::src::src::__support::frac64::Frac64;
use crate::third_party::llvm_libc::src::src::__support::math::exp2_accurate_128::{LOG2_E_192, exp2_eval_frac128};

pub static TANH_SMALL_W_128: rt::Const<[Frac128; 9]> = rt::Const::new([
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [6148914691236517121, 6148914691236517205] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [9838263505978399057, 38430716820228232] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [15928617104915859893, 243051408461264] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [1125674329683355615, 1538928444097] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [15584585475423362117, 9745230524] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [14028638030005675042, 61712289] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [10469423782247627195, 390797] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [13917250584680634954, 2474] } } },
    Frac128 { base: BigInt_128_0 { val: array_usize_2 { Data: [12388199255228803261, 15] } } },
]);

pub static TANH_SMALL_W_LO64: rt::Const<[Frac64; 4]> = rt::Const::new([
    Frac64 { base: BigInt_64_0 { val: array_usize_1 { Data: [1830679664756390736] } } },
    Frac64 { base: BigInt_64_0 { val: array_usize_1 { Data: [11592826023175344] } } },
    Frac64 { base: BigInt_64_0 { val: array_usize_1 { Data: [73359627635847] } } },
    Frac64 { base: BigInt_64_0 { val: array_usize_1 { Data: [446189567374] } } },
]);

#[inline(never)]
pub unsafe fn tanh_small_accurate_128(x: f64) -> f64 {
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
    // Scale m_x^2 / 4 by 2^(2 * exp_x + 8) to obtain w = 64 * x^2 in (0, 1) with
    // lsb = 2^-128. Since exp_x is in [-27, -4], shift_w = -2 * exp_x - 8 is in
    // [0, 46]:
    let shift_w = (-2i32).wrapping_mul(exp_x).wrapping_sub(8) as u32;
    let w: Frac128 = Frac128::new(m_x2.val).op_shr(shift_w as usize);
    // High-degree alternating Horner steps (k = 12, 11, 10, 9 -> 8) using 64-bit
    // multiplications since val[1] == 0 for c_9..c_12:
    let w_hi = Frac128::to_frac64(&raw const w);
    let mut p_lo: Frac64 = (*TANH_SMALL_W_LO64.p())[3];
    let mut i: i32 = 2;
    while i >= 0 {
        p_lo = Frac64::op_sub(
            (TANH_SMALL_W_LO64.p() as *const Frac64).offset(i as isize),
            Frac64::op_mul(&raw const p_lo, w_hi),
        );
        i = i.wrapping_sub(1);
    }
    {
        let mut t_3 = rt::room!(Frac64);
        Frac64::ctor(&raw mut t_3, *array_usize_2::op_index_const(&raw const (*TANH_SMALL_W_128.p())[8].base.val, 0));
        p_lo = Frac64::op_sub(&raw mut t_3, Frac64::op_mul(&raw const p_lo, w_hi));
    }
    // Low-degree alternating Horner steps (k = 7..0) in 128-bit fixed-point:
    let mut p = rt::room!(Frac128);
    Frac128::ctor_usize_array_ref(
        &raw mut p,
        &[
            *array_usize_1::op_index(&raw mut p_lo.base.val, 0),
            *array_usize_2::op_index_const(&raw const (*TANH_SMALL_W_128.p())[8].base.val, 1),
        ],
    );
    let mut i: i32 = 7;
    while i >= 0 {
        let a_5 = Frac128::op_mul(&raw const p, w);
        p = (*(TANH_SMALL_W_128.p() as *const Frac128).offset(i as isize)).op_sub(a_5);
        i = i.wrapping_sub(1);
    }
    // Reconstruction of |tanh(x)| = |x| - |x|^3 * P(64 * x^2):
    // Since y_poly = m_x3 * p represents m_x^3 * P(w) with lsb = 2^-125,
    // shifting right by shift = -2 * exp_x - 2 (in [6, 52]) aligns:
    //   2^(3 * exp_x) * m_x^3 * P(w)
    // to the same scale as m_x_frac (lsb = 2^(exp_x - 127)):
    let shift = (-2i32).wrapping_mul(exp_x).wrapping_sub(2) as u32;
    let y_poly = Frac128::op_mul(&raw const m_x3, p);
    let y_m: Frac128 = y_poly.op_shr(shift as usize);
    // Subtract |x|^3 * P(w) from |x| and round to double in the current rounding
    // mode (DFloat128 normalizes x_m if the leading bit shifts to bit 126):
    let x_m: BigInt_128_0 = m_x_frac.base.__llvm_libc_cr_op_sub_BigInt_128_0_ref_const_c1813(&mut { y_m.base });
    let mut r = rt::room!(DyadicFloat_128);
    DyadicFloat_128::ctor_Sign(&raw mut r, xbits.base.base.base.sign(), exp_x.wrapping_sub(127), x_m);
    DyadicFloat_128::to_f64_f64_void(&raw const r)
}

#[inline(never)]
pub unsafe fn tanh_accurate_128(x: f64) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    let exp_x: i32 = xbits.base.get_exponent();
    // Normalize |x|'s 53-bit mantissa to [2^63, 2^64):
    let mant_x = ((xbits.base.get_mantissa() as u64 | (1 << 52)) << 11) as usize;
    // 1-limb x 3-limb product for z = 2 * |x| * log2(e):
    //   2 * |x|           = 2^(exp_x - 62) * mant_x
    //   LOG2_E_192.log2_b has lsb = 2^-191
    //   p = mant_x * LOG2_E_192.log2_b has lsb = 2^(exp_x - 253).
    let mut p: BigInt_256_0 = {
        let mut t_1 = rt::room!(BigInt_64_0);
        BigInt_64_0::ctor_usize_void(&raw mut t_1, mant_x);
        BigInt_192_0::ful_mul_64(&raw const (*LOG2_E_192.p()).log2_b, &raw mut t_1)
    };
    // Since p.val[3] has lsb = 2^(exp_x - 61), the 2^-4 bit of z is at bit
    // shr = 57 - exp_x (in [53, 60]) of p.val[3]:
    let shr: i32 = 57i32.wrapping_sub(exp_x);
    let shl: i32 = exp_x.wrapping_add(7);
    let k_p = (*array_usize_4::op_index(&raw mut p.val, 3)).wrapping_shr(shr as u32) as i32;
    let u_lo: usize = (*array_usize_4::op_index(&raw mut p.val, 2)).wrapping_shl(shl as u32)
        | (*array_usize_4::op_index(&raw mut p.val, 1)).wrapping_shr(shr as u32);
    let u_hi: usize = (*array_usize_4::op_index(&raw mut p.val, 3)).wrapping_shl(shl as u32)
        | (*array_usize_4::op_index(&raw mut p.val, 2)).wrapping_shr(shr as u32);
    // Scale (u_lo, u_hi) from lsb = 2^-132 to u in [0, 2^-4) with lsb = 2^-128:
    let u: Frac128 = {
        let mut t_2 = rt::room!(Frac128);
        let t_3: [usize; 2] = [u_lo, u_hi];
        Frac128::ctor_usize_array_ref(&raw mut t_2, &raw const t_3);
        t_2.op_shr(4)
    };
    // Decompose k_p = 16 * hi_p + idx_p and evaluate
    // m_final = 2^(idx_p * 2^-4 + u) in [1, 2) with lsb = 2^-127:
    let hi_p: i32 = k_p >> 4;
    let idx_p = (k_p & 0x0f) as u32;
    let m_final = exp2_eval_frac128(idx_p, &raw const u);
    // Scale m_final and 2^-hi_p to lsb = 2^-126 so that both
    //   num = m_final - 2^-hi_p in (0.28, 2.0)
    //   den = m_final + 2^-hi_p in (1.0, 3.0)
    // fit in Frac128 without overflow:
    let m_half: Frac128 = m_final.op_shr(1);
    let mut one_neg_hi = rt::room!(Frac128);
    Frac128::ctor_usize_array_ref(
        &raw mut one_neg_hi,
        &[0, 1u64.wrapping_shl(62i32.wrapping_sub(hi_p) as u32) as usize],
    );
    let num: Frac128 = m_half.op_sub(one_neg_hi);
    let mut den: Frac128 = m_half.op_add(one_neg_hi);
    // Normalize den to d_norm in (1, 2) with lsb = 2^-127 (shift_d is 0 if
    // m_final + 2^-hi_p >= 2, or 1 if m_final + 2^-hi_p < 2):
    let shift_d = (*array_usize_2::op_index(&raw mut den.base.val, 1) >> 63 == 0) as u32;
    let mut d_norm: Frac128 = den.op_shl(shift_d as usize);
    let n_norm: Frac128 = num.op_shl(shift_d as usize);
    // Compute 126-bit reciprocal r2 ~ 1 / d_norm (lsb = 2^-128) via two
    // Newton-Raphson iterations starting from a 53-bit double reciprocal:
    //   r_{k+1} = r_k * (2 - d_norm * r_k).
    // Since d_norm * r_k has lsb = 2^-127, ~dr_k represents (2 - d_norm * r_k)
    // with lsb = 2^-127 to within 2^-127.
    // Convert (1.0 / d_d) * 2^62 in [2^61, 2^62] via signed int64_t and shift
    // left by 2 to avoid spurious FE_INVALID on x86-64 double-to-uint64_t
    // conversions of values >= 2^63:
    let d_hi_53 = (*array_usize_2::op_index(&raw mut d_norm.base.val, 1) >> 11).wrapping_add(1) as isize;
    let d_d: f64 = d_hi_53 as f64 * 2.220446049250313e-16;
    let r0_d: f64 = 1.0 / d_d * 4.611686018427388e18;
    let r0_hi: usize = (rt::f64_to_isize(r0_d) as usize) << 2;
    let mut r0 = rt::room!(Frac128);
    Frac128::ctor_usize_array_ref(&raw mut r0, &[0, r0_hi]);
    let dr0 = Frac128::op_mul(&raw const d_norm, r0);
    let r1: Frac128 = Frac128::op_mul(&raw const r0, Frac128::op_not(&raw const dr0)).op_shl(1);
    let dr1 = Frac128::op_mul(&raw const d_norm, r1);
    let r2: Frac128 = Frac128::op_mul(&raw const r1, Frac128::op_not(&raw const dr1)).op_shl(1);
    // Quotient q = n_norm * r2 ~ num / den = tanh(|x|) in (0.12, 1) with
    // lsb = 2^-127:
    let q = Frac128::op_mul(&raw const n_norm, r2);
    let mut r = rt::room!(DyadicFloat_128);
    DyadicFloat_128::ctor_Sign(&raw mut r, xbits.base.base.base.sign(), -127, q.base);
    DyadicFloat_128::to_f64_f64_void(&raw const r)
}
