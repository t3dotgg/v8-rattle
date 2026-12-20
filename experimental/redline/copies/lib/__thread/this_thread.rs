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

use crate::experimental::redline::copies::lib::__chrono::duration::{
    duration_cast_nanoseconds_i64_milli_0, op_cmp_i64_milli_i64_milli, op_cmp_i64_milli_rtf80_ratio_1,
    op_cmp_i64_nano_i64_milli,
};
use crate::imports::sleep_for;
use crate::lib::__chrono::duration::{duration_rtf80, milliseconds, nanoseconds};
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4,
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185, op_lt_partial_ordering,
};

pub unsafe fn sleep_for_i64_milli(__d: milliseconds) {
    if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
        op_cmp_i64_milli_i64_milli(__d, milliseconds::zero()),
        _CmpUnspecifiedParam { _empty: 0 },
    ) {
        let max = duration_rtf80 { __rep_: rt::f80_from_bits(0x89705f4100000000, 0x4020) };
        let mut ns = rt::room!(nanoseconds);
        if op_lt_partial_ordering(op_cmp_i64_milli_rtf80_ratio_1(__d, max), _CmpUnspecifiedParam { _empty: 0 }) {
            ns = duration_cast_nanoseconds_i64_milli_0(__d);
            if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                op_cmp_i64_nano_i64_milli(ns, __d),
                _CmpUnspecifiedParam { _empty: 0 },
            ) {
                nanoseconds::op_inc(&raw mut ns);
            }
        } else {
            ns = nanoseconds::max();
        }
        sleep_for(&raw const ns);
    }
}
