//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/clear_padding.h

use crate::src::d8::copies::lib::__atomic::support::c11::__cxx_atomic_compare_exchange_strong_State_Lambda;
use crate::src::d8::d8::Worker_State;

#[inline]
pub unsafe fn __clear_padding_if_needed_State_0(__obj: *mut Worker_State) -> *mut Worker_State { __obj }

// clang fails to inline the function when the memory order is a constant
#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_State_State_Lambda_0(
    __expected: *mut Worker_State,
    __value: Worker_State,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_State_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_strong_State_Lambda::call(__cas_func, __expected, __value)
}
