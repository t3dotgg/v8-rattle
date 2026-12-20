//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/min.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::src::compiler::backend::register_allocator::LifetimePosition;

#[inline]
pub unsafe fn min_f64___less(__a: *const f64, __b: *const f64, __comp: __Cr___less_9257e) -> *const f64 {
    if __comp.call_f64_f64(*__b, *__a) { __b } else { __a }
}

#[inline]
pub unsafe fn min_i32___less(__a: *const i32, __b: *const i32, __comp: __Cr___less_9257e) -> *const i32 {
    if __comp.__Cr_call_T_T_const_42_33d6d(*__b, *__a) { __b } else { __a }
}

#[inline]
pub unsafe fn min_usize___less(__a: *const usize, __b: *const usize, __comp: __Cr___less_9257e) -> *const usize {
    if __comp.call_usize_usize(*__b, *__a) { __b } else { __a }
}

#[inline]
pub unsafe fn min_LifetimePosition___less(
    __a: *const LifetimePosition,
    __b: *const LifetimePosition,
    __comp: __Cr___less_9257e,
) -> *const LifetimePosition {
    if __comp.call_LifetimePosition_61a7(*__b, *__a) { __b } else { __a }
}

#[inline]
pub unsafe fn min_f64(__a: *const f64, __b: *const f64) -> *const f64 {
    min_f64___less(__a, __b, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn min_i32(__a: *const i32, __b: *const i32) -> *const i32 {
    min_i32___less(__a, __b, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn min_usize(__a: *const usize, __b: *const usize) -> *const usize {
    min_usize___less(__a, __b, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn min_LifetimePosition(
    __a: *const LifetimePosition,
    __b: *const LifetimePosition,
) -> *const LifetimePosition {
    min_LifetimePosition___less(__a, __b, rt::zeroed!(__Cr___less_9257e))
}
