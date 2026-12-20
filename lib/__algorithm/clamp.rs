//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/clamp.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::comp::__Cr___less_9257e;

#[inline]
pub unsafe fn clamp_f64___less(
    __v: *const f64,
    __lo: *const f64,
    __hi: *const f64,
    __comp: __Cr___less_9257e,
) -> *const f64 {
    rt::check!(
        !__comp.call_f64_f64(*__hi, *__lo),
        __libcpp_verbose_abort_87ddb(
            c"%s".as_ptr(),
            c"clamp.h:30: libc++ Hardening assertion !__comp(__hi, __lo) failed: Bad bounds passed to std::clamp\n"
                .as_ptr()
        )
    );
    if __comp.call_f64_f64(*__v, *__lo) {
        __lo
    } else if __comp.call_f64_f64(*__hi, *__v) {
        __hi
    } else {
        __v
    }
}

#[inline]
pub unsafe fn clamp_u32___less(
    __v: *const u32,
    __lo: *const u32,
    __hi: *const u32,
    __comp: __Cr___less_9257e,
) -> *const u32 {
    rt::check!(
        !__comp.call_u32_u32(*__hi, *__lo),
        __libcpp_verbose_abort_87ddb(
            c"%s".as_ptr(),
            c"clamp.h:30: libc++ Hardening assertion !__comp(__hi, __lo) failed: Bad bounds passed to std::clamp\n"
                .as_ptr()
        )
    );
    if __comp.call_u32_u32(*__v, *__lo) {
        __lo
    } else if __comp.call_u32_u32(*__hi, *__v) {
        __hi
    } else {
        __v
    }
}

#[inline]
pub unsafe fn clamp_usize___less(
    __v: *const usize,
    __lo: *const usize,
    __hi: *const usize,
    __comp: __Cr___less_9257e,
) -> *const usize {
    rt::check!(
        !__comp.call_usize_usize(*__hi, *__lo),
        __libcpp_verbose_abort_87ddb(
            c"%s".as_ptr(),
            c"clamp.h:30: libc++ Hardening assertion !__comp(__hi, __lo) failed: Bad bounds passed to std::clamp\n"
                .as_ptr()
        )
    );
    if __comp.call_usize_usize(*__v, *__lo) {
        __lo
    } else if __comp.call_usize_usize(*__hi, *__v) {
        __hi
    } else {
        __v
    }
}

#[inline]
pub unsafe fn clamp_f64(__v: *const f64, __lo: *const f64, __hi: *const f64) -> *const f64 {
    clamp_f64___less(__v, __lo, __hi, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn clamp_u32(__v: *const u32, __lo: *const u32, __hi: *const u32) -> *const u32 {
    clamp_u32___less(__v, __lo, __hi, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn clamp_usize(__v: *const usize, __lo: *const usize, __hi: *const usize) -> *const usize {
    clamp_usize___less(__v, __lo, __hi, rt::zeroed!(__Cr___less_9257e))
}
