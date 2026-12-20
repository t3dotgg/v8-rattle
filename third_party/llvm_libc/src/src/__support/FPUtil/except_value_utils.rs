//===-- Common header for helpers to set exceptional values -----*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/except_value_utils.h

use crate::third_party::llvm_libc::src::src::__support::FPUtil::FEnvImpl::{
    raise_except_if_required, set_errno_if_required,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{FPBits_f64, FPRepSem_2_FPBits_f64};
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

// Helper functions to set results for exceptional cases.
#[inline]
pub unsafe fn round_result_slightly_down_f64(value_rn: f64) -> f64 {
    raise_except_if_required(0x20);
    value_rn
}

#[inline]
pub unsafe fn round_result_slightly_up_f64(value_rn: f64) -> f64 {
    raise_except_if_required(0x20);
    value_rn
}

// Set errno = ERANGE, raise FE_OVERFLOW | FE_INEXACT if required, and return
// the rounded overflow result (+/-inf or +/-max_normal) for the active
// rounding mode.
#[inline]
pub unsafe fn set_overflow_f64(sign: Sign) -> f64 {
    set_errno_if_required(34);
    FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::inf(sign))
}

// Set errno = ERANGE, raise FE_UNDERFLOW | FE_INEXACT if required, and return
// the rounded underflow result (+/-0.0 or +/-min_subnormal) for the active
// rounding mode.
#[inline]
pub unsafe fn set_underflow_f64(sign: Sign) -> f64 {
    set_errno_if_required(34);
    FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::zero(sign))
}
