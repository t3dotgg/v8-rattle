//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iter_swap.h

use crate::src::d8::copies::lib::__utility::pair::{pair_string_Counter_ptr, swap_string_Counter_ptr_0};

#[inline]
pub unsafe fn iter_swap_1f27(__a: *mut pair_string_Counter_ptr, __b: *mut pair_string_Counter_ptr) {
    swap_string_Counter_ptr_0(__a, __b);
}
