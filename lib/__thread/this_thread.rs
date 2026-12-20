// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__thread/this_thread.h

use crate::lib::__chrono::duration::{
    chrono_duration_cast_T_109_ca4b7, duration, duration_rtf80, nanoseconds, op_cmp, op_cmp_duration_rtf80_ref,
    op_cmp_nanoseconds_ref,
};
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4,
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185, op_lt_partial_ordering,
};
use crate::lib::__thread::support::pthread::__libcpp_thread_yield;
use crate::lib::ratio::ratio;

pub unsafe fn sleep_for<const N: isize, const M: i64, const K: isize, const L: i64>(__d: duration<i64, ratio<1, N>>) {
    if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
        op_cmp::<N>(__d, duration::<i64, ratio<1, N>>::zero()),
        _CmpUnspecifiedParam { _empty: 0 },
    ) {
        // The standard guarantees a 64bit signed integer resolution for nanoseconds,
        // so use INT64_MAX / 1e9 as cut-off point. Use a constant to avoid <climits>
        // and issues with long double folding on PowerPC with GCC.
        let max =
            duration_rtf80 { __rep_: rt::f80_from_bits(0x89705f4100000000, 0x4020), _of: std::marker::PhantomData };
        let mut ns: nanoseconds;
        if op_lt_partial_ordering(op_cmp_duration_rtf80_ref::<N, M>(__d, max), _CmpUnspecifiedParam { _empty: 0 }) {
            ns = chrono_duration_cast_T_109_ca4b7::<N, K, L>(__d);
            if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                op_cmp_nanoseconds_ref::<N, K, L>(ns, __d),
                _CmpUnspecifiedParam { _empty: 0 },
            ) {
                nanoseconds::op_inc(&raw mut ns);
            }
        } else {
            ns = nanoseconds::max();
        }
        crate::imports::sleep_for(&raw const ns);
    }
}

#[inline]
pub unsafe fn yield_() { __libcpp_thread_yield(); }
