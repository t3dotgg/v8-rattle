//===-- Extra range reduction steps for accurate pass of logarithms -------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/log_range_reduction.h

use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat, quick_add};
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::math::common_constants::{S2, S3, S4};
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;
use rt::{Place as _, Ptr, Text as _};

/// Struct to store -log*(r) for 4 range reduction steps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogRR {
    pub step_1: [DyadicFloat<128, 2>; 128],
    pub step_2: [DyadicFloat<128, 2>; 193],
    pub step_3: [DyadicFloat<128, 2>; 161],
    pub step_4: [DyadicFloat<128, 2>; 130],
}

/// Perform logarithm range reduction steps 2-4.
/// Inputs from the first step of range reduction:
///   m_x : the reduced argument after the first step of range reduction
///         satisfying  -2^-8 <= m_x < 2^-7  and  ulp(m_x) >= 2^-60.
///   idx1: index of the -log(r1) table from the first step.
/// Outputs of the extra range reduction steps:
///   sum: adding -log(r1) - log(r2) - log(r3) - log(r4) to the resulted sum.
///   return value: the reduced argument v satisfying:
///                 -0x1.0002143p-29 <= v < 0x1p-29,  and  ulp(v) >= 2^(-125).
#[inline]
pub unsafe fn log_range_reduction(
    m_x: f64,
    log_table: Ptr<LogRR>,
    sum: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    let v: isize = rt::f64_to_isize(m_x * 1.152921504606847e18); // ulp = 2^-60
    // Range reduction - Step 2
    // Output range: vv2 in [-0x1.3ffcp-15, 0x1.3e3dp-15].
    // idx2 = trunc(2^14 * (v + 2^-8 + 2^-15))
    let idx2 = (v.wrapping_add(0x10_2000_0000_0000) >> 46) as usize;
    *sum.m() = quick_add::<_, _, 128, { BigInt::<128, 2>::WORD_COUNT }>(
        *sum,
        *log_table.step_2.p().cast::<DyadicFloat<128, 2>>().add(idx2),
    );
    let s2 = *S2.p().cast::<i32>().add(idx2) as isize; // |s| <= 2^-7, ulp = 2^-16
    let sv2 = s2.wrapping_mul(v); // |s*v| < 2^-14, ulp = 2^(-60-16) = 2^-76
    let spv2 = (s2 << 44).wrapping_add(v); // |s + v| < 2^-14, ulp = 2^-60
    let vv2 = (spv2 << 16).wrapping_add(sv2); // |vv2| < 2^-14, ulp = 2^-76
    // Range reduction - Step 3
    // Output range: vv3 in [-0x1.01928p-22 , 0x1p-22]
    // idx3 = trunc(2^21 * (v + 80*2^-21 + 2^-22))
    let idx3 = (vv2.wrapping_add(0x2840_0000_0000_0000) >> 55) as usize;
    *sum.m() = quick_add::<_, _, 128, { BigInt::<128, 2>::WORD_COUNT }>(
        *sum,
        *log_table.step_3.p().cast::<DyadicFloat<128, 2>>().add(idx3),
    );
    let s3 = *S3.p().cast::<i32>().add(idx3) as isize; // |s| < 2^-13, ulp = 2^-21
    let spv3 = (s3 << 55).wrapping_add(vv2); // |s + v| < 2^-21, ulp = 2^-76
    // |s*v| < 2^-27, ulp = 2^(-76-21) = 2^-97
    let sv3 = (s3 as i128).wrapping_mul(vv2 as i128);
    // |vv3| < 2^-21, ulp = 2^-97
    let vv3 = ((spv3 as i128) << 21).wrapping_add(sv3);
    // Range reduction - Step 4
    // Output range: vv4 in [-0x1.0002143p-29 , 0x1p-29]
    // idx4 = trunc(2^21 * (v + 65*2^-28 + 2^-29))
    let idx4 = (((vv3 >> 68) as i32).wrapping_add(131) >> 1) as usize;
    *sum.m() = quick_add::<_, _, 128, { BigInt::<128, 2>::WORD_COUNT }>(
        *sum,
        *log_table.step_4.p().cast::<DyadicFloat<128, 2>>().add(idx4),
    );
    let s4 = *S4.p().cast::<i32>().add(idx4) as i128; // |s| < 2^-21, ulp = 2^-28
    // |s + v| < 2^-28, ulp = 2^-97
    let spv4 = (s4 << 69).wrapping_add(vv3);
    // |s*v| < 2^-42, ulp = 2^(-97-28) = 2^-125
    let sv4 = s4.wrapping_mul(vv3);
    // |vv4| < 2^-28, ulp = 2^-125
    let vv4 = (spv4 << 28).wrapping_add(sv4);
    let mut t = rt::room!(BigInt<128, 2>);
    let mut t_2 = rt::room!(BigInt<128, 2>);
    let mut t_3 = rt::room!([usize; 2]);
    let mut t_4 = rt::room!([usize; 2]);
    if vv4 < 0 {
        rt::local!(
            v_2 = DyadicFloat::<128, 2>::construct_with_sign(Sign::NEG, -125, *{
                t.construct::<{ BigInt::<128, 2>::WORD_COUNT }>({
                    t_3 = [vv4.wrapping_neg() as usize, (vv4.wrapping_neg() >> 64) as usize];
                    t_3.p()
                });
                t.p()
            })
        );
        *v_2
    } else {
        rt::local!(
            v_2 = DyadicFloat::<128, 2>::construct_with_sign(Sign::POS, -125, *{
                t_2.construct::<{ BigInt::<128, 2>::WORD_COUNT }>({
                    t_4 = [vv4 as usize, (vv4 >> 64) as usize];
                    t_4.p()
                });
                t_2.p()
            })
        );
        *v_2
    }
}
