//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/max.h

use crate::lib::__algorithm::comp::__less;
use crate::src::base::platform::time::TimeDelta;
use crate::src::compiler::backend::register_allocator::LifetimePosition;
use crate::src::flags::flags::FlagValue_i32;

#[inline]
pub unsafe fn max_f64___less(__a: *const f64, __b: *const f64, __comp: __less) -> *const f64 {
    if __comp.call_f64_f64(*__a, *__b) { __b } else { __a }
}

#[inline]
pub unsafe fn max_i32___less(__a: *const i32, __b: *const i32, __comp: __less) -> *const i32 {
    if __comp.call_i32_i32(*__a, *__b) { __b } else { __a }
}

#[inline]
pub unsafe fn max_usize___less(__a: *const usize, __b: *const usize, __comp: __less) -> *const usize {
    if __comp.call_usize_usize(*__a, *__b) { __b } else { __a }
}

#[inline]
pub unsafe fn max_TimeDelta___less(__a: *const TimeDelta, __b: *const TimeDelta, __comp: __less) -> *const TimeDelta {
    if __comp.call_TimeDelta_TimeDelta(*__a, *__b) { __b } else { __a }
}

#[inline]
pub unsafe fn max_FlagValue_i32___less(
    __a: *const FlagValue_i32,
    __b: *const FlagValue_i32,
    __comp: __less,
) -> *const FlagValue_i32 {
    if __comp.call_FlagValue_i32_FlagValue_i32(*__a, *__b) { __b } else { __a }
}

#[inline]
pub unsafe fn max_LifetimePosition___less(
    __a: *const LifetimePosition,
    __b: *const LifetimePosition,
    __comp: __less,
) -> *const LifetimePosition {
    if __comp.call_LifetimePosition_61a7(*__a, *__b) { __b } else { __a }
}

#[inline]
pub unsafe fn max_f64(__a: *const f64, __b: *const f64) -> *const f64 { max_f64___less(__a, __b, rt::zeroed!(__less)) }

#[inline]
pub unsafe fn max_i32(__a: *const i32, __b: *const i32) -> *const i32 { max_i32___less(__a, __b, rt::zeroed!(__less)) }

#[inline]
pub unsafe fn max_usize(__a: *const usize, __b: *const usize) -> *const usize {
    max_usize___less(__a, __b, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn max_TimeDelta(__a: *const TimeDelta, __b: *const TimeDelta) -> *const TimeDelta {
    max_TimeDelta___less(__a, __b, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn max_FlagValue_i32(__a: *const FlagValue_i32, __b: *const FlagValue_i32) -> *const FlagValue_i32 {
    max_FlagValue_i32___less(__a, __b, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn max_LifetimePosition(
    __a: *const LifetimePosition,
    __b: *const LifetimePosition,
) -> *const LifetimePosition {
    max_LifetimePosition___less(__a, __b, rt::zeroed!(__less))
}
