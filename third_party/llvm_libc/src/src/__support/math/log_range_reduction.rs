//===-- Extra range reduction steps for accurate pass of logarithms -------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/log_range_reduction.h

use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat_128, quick_add_128};
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt_128_0;
use crate::third_party::llvm_libc::src::src::__support::math::common_constants::{S2, S3, S4};
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

// Struct to store -log*(r) for 4 range reduction steps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogRR {
    pub step_1: [DyadicFloat_128; 128],
    pub step_2: [DyadicFloat_128; 193],
    pub step_3: [DyadicFloat_128; 161],
    pub step_4: [DyadicFloat_128; 130],
}

#[inline]
pub unsafe fn log_range_reduction(m_x: f64, log_table: *const LogRR, sum: *mut DyadicFloat_128) -> DyadicFloat_128 {
    let v: isize = rt::f64_to_isize(m_x * 1.152921504606847e18);
    // Range reduction - Step 2
    // Output range: vv2 in [-0x1.3ffcp-15, 0x1.3e3dp-15].
    // idx2 = trunc(2^14 * (v + 2^-8 + 2^-15))
    let idx2 = (v.wrapping_add(0x10_2000_0000_0000) >> 46) as usize;
    *sum = quick_add_128(*sum, *(&raw const (*log_table).step_2 as *const DyadicFloat_128).add(idx2));
    let s2 = *(S2.p() as *const i32).add(idx2) as isize;
    let sv2: isize = s2.wrapping_mul(v);
    let spv2: isize = (s2 << 44).wrapping_add(v);
    let vv2: isize = (spv2 << 16).wrapping_add(sv2);
    // Range reduction - Step 3
    // Output range: vv3 in [-0x1.01928p-22 , 0x1p-22]
    // idx3 = trunc(2^21 * (v + 80*2^-21 + 2^-22))
    let idx3 = (vv2.wrapping_add(0x2840_0000_0000_0000) >> 55) as usize;
    *sum = quick_add_128(*sum, *(&raw const (*log_table).step_3 as *const DyadicFloat_128).add(idx3));
    let s3 = *(S3.p() as *const i32).add(idx3) as isize;
    let spv3: isize = (s3 << 55).wrapping_add(vv2);
    // |s*v| < 2^-27, ulp = 2^(-76-21) = 2^-97
    let sv3: i128 = (s3 as i128).wrapping_mul(vv2 as i128);
    // |vv3| < 2^-21, ulp = 2^-97
    let vv3: i128 = ((spv3 as i128) << 21).wrapping_add(sv3);
    // Range reduction - Step 4
    // Output range: vv4 in [-0x1.0002143p-29 , 0x1p-29]
    // idx4 = trunc(2^21 * (v + 65*2^-28 + 2^-29))
    let idx4 = (((vv3 >> 68) as i32).wrapping_add(131) >> 1) as usize;
    *sum = quick_add_128(*sum, *(&raw const (*log_table).step_4 as *const DyadicFloat_128).add(idx4));
    let s4 = *(S4.p() as *const i32).add(idx4) as i128;
    // |s + v| < 2^-28, ulp = 2^-97
    let spv4: i128 = (s4 << 69).wrapping_add(vv3);
    // |s*v| < 2^-42, ulp = 2^(-97-28) = 2^-125
    let sv4: i128 = s4.wrapping_mul(vv3);
    // |vv4| < 2^-28, ulp = 2^-125
    let vv4: i128 = (spv4 << 28).wrapping_add(sv4);
    {
        let mut t_2 = rt::room!(BigInt_128_0);
        let mut t_4 = rt::room!(BigInt_128_0);
        let mut t_5 = rt::room!([usize; 2]);
        let mut t_6 = rt::room!([usize; 2]);
        if vv4 < 0 {
            let mut v_1 = rt::room!(DyadicFloat_128);
            t_5 = [vv4.wrapping_neg() as usize, (vv4.wrapping_neg() >> 64) as usize];
            BigInt_128_0::ctor_2(&raw mut t_2, &raw const t_5);
            DyadicFloat_128::ctor_Sign(&raw mut v_1, Sign::NEG, -125, t_2);
            v_1
        } else {
            let mut v_3 = rt::room!(DyadicFloat_128);
            t_6 = [vv4 as usize, (vv4 >> 64) as usize];
            BigInt_128_0::ctor_2(&raw mut t_4, &raw const t_6);
            DyadicFloat_128::ctor_Sign(&raw mut v_3, Sign::POS, -125, t_4);
            v_3
        }
    }
}
