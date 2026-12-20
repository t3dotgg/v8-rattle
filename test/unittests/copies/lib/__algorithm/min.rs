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
use crate::lib::third_party::abseil_cpp::absl::time::time::Time;

#[inline]
pub unsafe fn min_Time___less(__a: *const Time, __b: *const Time, __comp: __Cr___less_9257e) -> *const Time {
    if __comp.call_Time_Time(*__b, *__a) { __b } else { __a }
}

#[inline]
pub unsafe fn min_Time(__a: *const Time, __b: *const Time) -> *const Time {
    min_Time___less(__a, __b, rt::zeroed!(__Cr___less_9257e))
}
