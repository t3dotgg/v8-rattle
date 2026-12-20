//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_range.h

use crate::src::builtins::copies::lib::__algorithm::unwrap_iter::__unwrap_iter_6d3b;
use crate::src::builtins::copies::lib::__utility::pair::pair_5f5e;
use crate::src::copies::lib::__utility::pair::pair_const_i8_ptr_i32;

#[inline]
pub unsafe fn __unwrap_range_ae0b(
    __first: *const pair_const_i8_ptr_i32,
    __last: *const pair_const_i8_ptr_i32,
) -> pair_5f5e {
    pair_5f5e::new_bc87(__unwrap_iter_6d3b(__first), __unwrap_iter_6d3b(__last))
}
