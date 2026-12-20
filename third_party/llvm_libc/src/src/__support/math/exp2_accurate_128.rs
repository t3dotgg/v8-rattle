//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// 128-bit accurate path for double-precision exp2(x).
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/exp2_accurate_128.h
use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::FPBits_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::DyadicFloat;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::frac128::Frac128;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

pub static EXP2_MID_FRAC128: rt::Const<[Frac128; 16]> = rt::Const::new([
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [0, 9223372036854775808] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [14252023153203397042, 9631725603661576980] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [18150740731657272464, 10058158527438640870] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [1141338015094458840, 10503471249702896438] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [5092765340388226806, 10968499650544839023] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [11570063045161516497, 11454116617628225965] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [2070951462930771995, 11961233684655323370] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [5296418742855151300, 12490802742373206726] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [6448461645324402335, 13043817825332782212] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [12142020938741821306, 13621316977754388158] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [4479622342772629303, 14224384202002324189] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [16300079079056656109, 14854151493325717731] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [4154161335399956446, 15511800964685064948] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [457279208969941962, 16198567065652879633] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [15000775347386864891, 16915738899553466670] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [8907289360120418243, 17664662643191237676] } } },
]);

pub static EXP2_POLY_128: rt::Const<[Frac128; 15]> = rt::Const::new([
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [14547668686819489455, 12786308645202655659] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [16009558755140616654, 4431396893595737424] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [11084398123451731872, 1023870087579328453] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [4149922018510373975, 177423166116318949] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [4739473054050783153, 24596073471909060] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [13233131900203959783, 2841449829983171] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [3761896451215039627, 281363276907910] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [2602027206786285243, 24378270262728] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [8640001286357474530, 1877525477726] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [18336900061864677602, 130140149131] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [3014906877463857609, 8200570669] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [15083422390362138758, 473683636] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [15627065588823219514, 25255517] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [5267261868196844315, 1254403] } } },
    Frac128 { base: BigInt::<128, 2> { val: array::<2> { Data: [10168432503249575164, 49696] } } },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpBase192 {
    pub base_exp: i32,
    pub log2_b: BigInt<192, 3>,
}

pub static LOG2_E_192: rt::Const<ExpBase192> = rt::Const::new(ExpBase192 {
    base_exp: 0,
    log2_b: BigInt::<192, 3> {
        val: array::<3> { Data: [16958157787574655577, 13729222160132423304, 13306513097844322491] },
    },
});

pub static LOG2_10_192: rt::Const<ExpBase192> = rt::Const::new(ExpBase192 {
    base_exp: 1,
    log2_b: BigInt::<192, 3> {
        val: array::<3> { Data: [15666991754059689295, 5272579365147761484, 15319689349413178110] },
    },
});

#[inline]
pub unsafe fn exp2_eval_frac128(idx: u32, u: *const Frac128) -> Frac128 {
    // p ~ (2^u - 1) / u
    let mut p = (*EXP2_POLY_128.p())[14];
    let mut i: i32 = 13;
    while i >= 0 {
        p = Frac128::op_mul(&raw const p, *u).op_add(*(EXP2_POLY_128.p() as *const Frac128).offset(i as isize));
        i = i.wrapping_sub(1);
    }
    // Reconstruction:
    //   u * p ~ 2^u - 1           (lsb = 2^-128)
    //   m     = 2^(idx * 2^-4)    (lsb = 2^-127)
    //   m + m * (u * p) ~ m * 2^u (lsb = 2^-127)
    let m = *(EXP2_MID_FRAC128.p() as *const Frac128).offset(idx as isize);
    let a_1 = Frac128::op_mul(&raw const m, Frac128::op_mul(u, p));
    m.op_add(a_1)
}

#[inline]
pub unsafe fn exp2_df128(z: *const DyadicFloat<128, 2>, lo: usize) -> DyadicFloat<128, 2> {
    // z.mantissa has lsb = 2^z.exponent, so the 2^-4 bit of |z| is at bit
    // (-4 - z.exponent) of z.mantissa, leaving
    //   shift = 128 - (-4 - z.exponent) = z.exponent + 132 bits
    // at or above 2^-4 in z.mantissa.val[1].
    // After range reduction, 2^-54 < |z| < 2^11 and z.exponent is in
    // [-181, -117], so shift is in [-49, 15].
    let shift = (*z).exponent.wrapping_add(132);
    let mut k: i32 = 0;
    let mut frac: BigInt<128, 2> = if shift > 0 {
        // |z| >= 2^-5 (all |z| >= 2^-4, plus 2^-5 <= |z| < 2^-4 with k = 0 when
        // bit 127 of z.mantissa is 0): split
        //   |z| = k * 2^-4 + frac * 2^-132.
        // Here shift is in [1, 15] and shr = 64 - shift is in [49, 63], so all
        // 64-bit shifts below are strictly in [1, 63] (no undefined behavior).
        let shr: i32 = 64i32.wrapping_sub(shift);
        // k = floor(|z| * 2^4)
        k = (*array::<2>::op_index_const(&raw const (*z).mantissa.val, 1)).wrapping_shr(shr as u32) as i32;
        // Shift z.mantissa left by shift and fill the low shift bits from lo:
        {
            let mut t_1 = rt::room!(BigInt<128, 2>);
            let t_2: [usize; 2] = [
                (*array::<2>::op_index_const(&raw const (*z).mantissa.val, 0)).wrapping_shl(shift as u32)
                    | lo.wrapping_shr(shr as u32),
                (*array::<2>::op_index_const(&raw const (*z).mantissa.val, 1)).wrapping_shl(shift as u32)
                    | (*array::<2>::op_index_const(&raw const (*z).mantissa.val, 0)).wrapping_shr(shr as u32),
            ];
            BigInt::<128, 2>::ctor_usize_array_ref::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(
                &raw mut t_1,
                &raw const t_2,
            );
            t_1
        }
    } else {
        // |z| < 2^-4: k = 0 and frac = |z| * 2^132, with -shift in [0, 49].
        (*z).mantissa.__llvm_libc_cr_op_shr_usize_const_e7c8a(shift.wrapping_neg() as usize)
    };
    if (*z).sign.is_neg() {
        if BigInt::<128, 2>::is_zero(&raw const frac) {
            k = k.wrapping_neg();
        } else {
            // One's-complement negation on frac (differs from two's-complement by
            // 2^-132 = 2^-4 * lsb(u)):
            //   -|z| ~ (-k - 1) * 2^-4 + (2^-4 - (frac + 1) * 2^-132).
            frac = BigInt::<128, 2>::op_not(&raw const frac);
            k = !k;
        }
    }
    // Decompose:
    //   k * 2^-4 = hi + idx * 2^-4
    // and scale frac from lsb = 2^-132 to u in [0, 2^-4) with lsb = 2^-128:
    let hi = k >> 4;
    let idx = (k & 0x0f) as u32;
    let u = Frac128::new(frac.__llvm_libc_cr_op_shr_usize_const_e7c8a(4).val);
    let mut m_final = exp2_eval_frac128(idx, &raw const u);
    // For tiny negative inputs x = -a - a^2 / 2 (where 1 - a is an exact double),
    //   exp(x) = (1 - a) + a^3 / 3 + O(a^4)
    // is strictly greater than 1 - a by a residual that can be smaller than
    // 2^-128 (down to ~2^-155 for a = 2^-51).
    //
    // When z in (-2^-4, 0) (shift <= 0 and z < 0), the downward truncations of
    // u, u * p, and m * (u * p) bias m_final by:
    //   (-5, 0) * lsb(m_final).
    // Adding 5 shifts this error to:
    //   (0, 5) * lsb(m_final),
    // so 2^-1 * m_final is strictly above 1 - a (preserving a non-zero sticky bit
    // in all rounding modes).
    if shift <= 0 && (*z).sign.is_neg() {
        {
            let mut t_3 = rt::room!(Frac128);
            Frac128::ctor(&raw mut t_3, 5);
            Frac128::op_add_assign(&raw mut m_final, t_3);
        }
    }
    // Since m_final is in [1, 2) with lsb = 2^-127, its leading bit is already
    // at bit 127, so r is normalized with exponent = hi - 127:
    rt::local!(r, DyadicFloat<128, 2>);
    DyadicFloat::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(r);
    (*r).sign = Sign::POS;
    (*r).exponent = hi.wrapping_sub(127);
    (*r).mantissa = BigInt::<128, 2>::new(m_final.base.val);
    *r
}

#[inline(never)]
pub unsafe fn exp_accurate_128(x: f64, log2_base: *const ExpBase192) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    let exp_x = xbits.base.get_exponent();
    // Normalize |x|'s 53-bit mantissa to [2^63, 2^64):
    let mant_x = (xbits.base.get_mantissa() | (1 << 52)) << 11;
    rt::local!(z, DyadicFloat<128, 2>);
    DyadicFloat::<128, 2>::ctor::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(z);
    (*z).sign = xbits.base.base.base.internal_sign_const_a8b5d();
    let mut w0: usize = 0;
    if !log2_base.is_null() {
        // 1-limb x 3-limb product:
        //   mant_x            has lsb = 2^(exp_x - 63)
        //   log2_base->log2_b has lsb = 2^(base_exp - 191)
        //   p = mant_x * log2_base->log2_b has lsb = 2^(exp_x + base_exp - 254)
        let mut p: BigInt<256, 4> = {
            let mut t_1 = rt::room!(BigInt<64, 1>);
            BigInt::<64, 1>::ctor_usize::<{ BigInt::<64, 1>::__llvm_libc_cr_WORD_COUNT_a7428 }>(&raw mut t_1, mant_x);
            BigInt::<192, 3>::ful_mul::<256, 4>(&raw const (*log2_base).log2_b, &raw mut t_1)
        };
        // Extract the top 192 bits (p.val[3], p.val[2], p.val[1]) as
        // (z.mantissa, w0):
        (*z).exponent = exp_x.wrapping_add((*log2_base).base_exp).wrapping_sub(126);
        {
            let mut t_2 = rt::room!(BigInt<128, 2>);
            let t_3: [usize; 2] = [*array::<4>::op_index(&raw mut p.val, 2), *array::<4>::op_index(&raw mut p.val, 3)];
            BigInt::<128, 2>::ctor_usize_array_ref::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(
                &raw mut t_2,
                &raw const t_3,
            );
            (*z).mantissa = t_2;
        }
        w0 = *array::<4>::op_index(&raw mut p.val, 1);
    } else {
        // For b = 2, log2(b) = 1, so z = x directly:
        (*z).exponent = exp_x.wrapping_sub(127);
        {
            let mut t_4 = rt::room!(BigInt<128, 2>);
            let t_5: [usize; 2] = [0, mant_x];
            BigInt::<128, 2>::ctor_usize_array_ref::<{ BigInt::<128, 2>::__llvm_libc_cr_WORD_COUNT_20684 }>(
                &raw mut t_4,
                &raw const t_5,
            );
            (*z).mantissa = t_4;
        }
    }
    DyadicFloat::<128, 2>::fputil_to_f64_f64_void_const_496_c8e2d(&exp2_df128(z, w0))
}
