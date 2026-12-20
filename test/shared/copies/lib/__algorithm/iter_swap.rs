//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iter_swap.h

use crate::test_::shared::copies::lib::__utility::swap::swap_i8;

#[inline]
pub unsafe fn iter_swap_i8_ptr_i8_ptr(__a: *mut i8, __b: *mut i8) { swap_i8(__a, __b); }
